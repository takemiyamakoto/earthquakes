"""A phase and lag diagnostic for the same eleven locations.

Phases are angles of the local resolved ocean-loading stress, in radians
internally. At a positive peak the phasor points right (angle zero).
"""
from itertools import permutations
import json

import numpy as np

if __package__:
    from . import loading_receivers as receivers, loading_state as state
else:
    import loading_receivers as receivers, loading_state as state

PLAN = state.STUDY / "m2-plan.md"
PREVIOUS = state.STUDY / "receivers-results.json"
SPEED = 28.9841042  # nominal degrees/hour, NOAA M2
PERIOD = 360./SPEED
BANDS = ("shallow", "deep")
STEPS = {"first_middle": (0, 1), "middle_last": (1, 2), "first_last": (0, 2)}


def complex_pair(x):
    x = np.asarray(x, dtype=float)
    if x.shape[-1] != 2 or not np.isfinite(x).all():
        raise ValueError("invalid complex coefficients")
    return x[..., 0]+1j*x[..., 1]


def unit(z):
    if np.any(abs(z) == 0):
        raise ValueError("no phase at zero amplitude")
    return z/abs(z)


def hours(z):
    return np.angle(z)*PERIOD/(2*np.pi) if abs(z) > 1e-12 else None


def projection(z, delay):
    """Positive delay samples stress earlier, at t minus delay."""
    return (z*np.exp(-2j*np.pi*delay/PERIOD)).real


def clocks(p, d, response, centered):
    cache = json.loads((state.CACHE/"m2-clock.json").read_text())
    if cache["state_sha256"] != state.sha(state.CACHE/"state-input.json"):
        raise ValueError("different M2 panel")
    original = json.loads((state.CACHE/"receivers.json").read_text())["targets"]
    targets = cache["targets"]
    for u, v in zip(targets, original, strict=True):
        if abs(u["time"]-v["time"]) > 1e-8 or u["month"][u["index"]] != u["lag"][0]:
            raise ValueError("different clock order or control day")
    # Rust stored the response as [real, -imaginary] for real dot products.
    wave = complex_pair(response[:, :2]).conj()
    dates = complex_pair(np.array([q["times"] for q in original])[:, :, :2])
    lagged = complex_pair([q["lag"] for q in targets])
    means = complex_pair([q["year_mean"] for q in targets])
    if not (np.array_equal(dates[:, 0], lagged[:, 0])
            and np.allclose(dates.mean(axis=1), means[:, 0], atol=1e-12, rtol=0.)):
        raise ValueError("different M2 phases")
    raw = wave[:, None]*dates
    stress = raw-raw.mean(axis=1, keepdims=True)
    replay = receivers.project(response[:, :2], centered[:, :, :2])
    if not np.allclose(stress.real, replay, atol=1e-8, rtol=0):
        raise ValueError("incorrect phase or stress sign")
    origin = complex_pair([q["origin"] for q in targets])
    offsets = np.array([q["centroid_minus_origin_s"] for q in targets])
    month = np.array([complex_pair(q["month"]).mean() for q in targets])
    ok, dist = receivers.groups(p, receivers.THREE, np.ones(len(wave)))
    if not ok.all() or not np.array_equal(p.group//2, d.era[p.index]):
        raise ValueError("different eras")
    fixed = (dist @ wave).mean(axis=2)[p.cell_index, p.group % 2]
    controls = {"origin": wave*(origin-means[:, 0]),
                "month": wave*(dates[:, 0]-month),
                "fixed": fixed*(dates[:, 0]-means[:, 0])}
    return (raw, stress, controls, cache["hours"], wave[:, None]*(lagged-means),
            [offsets.min(), np.median(offsets), offsets.max()])


def weights(p):
    """Linear map to six means, ordered [era, depth, event]."""
    return np.stack([(p.group == k)*p.weight[p.cell_index]/p.counts.ravel()[p.code]
                     for k in range(6)]).reshape(3, 2, -1)


def year_means(p, years, x):
    """Joint bootstrap of complex means, keeping both quadratures paired."""
    used, idx = np.unique(years, return_inverse=True)
    draws = state.cycle.DRAWS
    rng = np.random.default_rng(29173)
    batch = np.zeros((draws, len(used)))
    for ok in (used < 2000, (used >= 2000) & (used < 2014), used >= 2014):
        n = ok.sum()
        batch[:, ok] = rng.multinomial(n, np.full(n, 1./n), draws)
    cells, denominator = [], np.zeros(draws)
    total = np.zeros((draws, 6, x.shape[1]), dtype=complex)
    for i in range(p.size):
        mask = p.cell_index == i
        indicators = p.group[mask] == np.arange(6)[:, None]
        z = batch[:, idx[mask]][:, None, :]*indicators
        counts = z.sum(axis=2)
        valid = counts.min(axis=1) > 0
        scale = valid/(1./np.maximum(counts, 1.)).sum(axis=1)
        cells.append(valid)
        denominator += scale
        z *= (scale[:, None]/np.maximum(counts, 1.))[:, :, None]
        total += z @ x[mask]
    ok = denominator > 0
    return ((total[ok]/denominator[ok, None, None]).reshape(-1, 3, 2, x.shape[1]),
            np.median(np.sum(cells, axis=0)))


def group_info(u, amplitude, z, boot, random):
    # A radius based on joint complex variation retains the wrap at ±π.
    # It is a sensitivity statistic, not a calibrated confidence set.
    radius = np.percentile(abs(boot-u), 95)
    return {"unit_re": u.real, "unit_im": u.imag, "r": abs(u), "phase_h": hours(u),
            "mean_amplitude_pa": amplitude, "real_pa": z.real, "imag_pa": z.imag,
            "stress_phase_h": hours(z), "year_radius_95": radius,
            "year_disk_includes_zero": bool(radius >= abs(u)),
            "phase_shift_tail": tail(abs(u), abs(random))}


def tail(value, draws):
    return (1+int((draws >= value).sum()))/(len(draws)+1)


def split_product(a, b):
    """Split Δ[A R cos(angle)] without choosing an order of replacement."""
    terms = np.zeros(3)
    for order in permutations(range(3)):
        x = np.array(a, dtype=float)
        for k in order:
            old = x.prod()
            x[k] = b[k]
            terms[k] += (x.prod()-old)/6.
    return terms


def accounting(u, amplitude, uncentered, centered, i, j):
    # Shapes [era, band]. Any unresolved zero resultant carries no
    # direction, making the rotation/length attribution nonidentifiable.
    if (abs(u[[i, j]]) < 1e-12).any():
        raise ValueError("cannot assign a rotation to a zero resultant")
    factors = np.stack([amplitude, abs(u), u.real/abs(u)], axis=-1)
    terms = np.array([split_product(factors[i, k], factors[j, k]) for k in range(2)])
    cov = uncentered.real - amplitude*u.real
    correction = (centered-uncentered).real
    values = np.column_stack((terms, cov[j]-cov[i], correction[j]-correction[i],
                              (centered[j]-centered[i]).real))
    if not np.allclose(values[:, :-1].sum(axis=1), values[:, -1], rtol=0, atol=1e-8):
        raise ValueError("incomplete phase attribution")
    keys = ("amplitude", "concentration", "direction", "covariance", "centering", "total")
    return {name: dict(zip(keys, v)) for name, v in
            zip((*BANDS, "gap"), [*values, values[1]-values[0]])}


def contrast(q):
    """Add gap to shallow and deep in the last dimension."""
    return np.concatenate((q, q[..., 1:2]-q[..., :1]), axis=-1)


def timing(p, years, raw, stress, offsets):
    w = weights(p)
    phase = unit(raw)
    u = w @ phase[:, 0]
    a, unc = w @ abs(raw[:, 0]), w @ raw[:, 0]
    z = w @ stress[:, 0]
    draws, cells = year_means(p, years, np.stack((phase[:, 0], stress[:, 0]), axis=-1))
    boot_u, boot_z = draws[..., 0], draws[..., 1]
    null_u = (w @ np.take_along_axis(phase, offsets, axis=1)).transpose(2, 0, 1)
    null_z = (w @ np.take_along_axis(stress, offsets, axis=1)).transpose(2, 0, 1)
    groups = {name: [{"n": int(p.counts[:, 2*j+k].sum()),
                      **group_info(u[j,k], a[j,k], z[j,k], boot_u[:,j,k], null_u[:,j,k])}
                     for j in range(3)] for k, name in enumerate(BANDS)}
    out = {}
    for key, (i, j) in STEPS.items():
        components = accounting(u, a, unc, z, i, j)
        summary = {}
        for k, name in enumerate((*BANDS, "gap")):
            dz = contrast(z[j]-z[i])[k]
            du = contrast(u[j]-u[i])[k]
            rz = contrast(null_z[:,j]-null_z[:,i])[:, k]
            ru = contrast(null_u[:,j]-null_u[:,i])[:, k]
            bz = contrast(boot_z[:,j]-boot_z[:,i])[:, k]
            stats = {"change_pa": dz.real, "quadrature_change_pa": dz.imag,
                     "maximum_abs_pa": abs(dz), "positive_max_h": hours(dz),
                     "unit_change_length": abs(du), "unit_free_phase_tail": tail(abs(du), abs(ru)),
                     "zero_lag_tail": tail(abs(dz.real), abs(rz.real)),
                     "free_phase_tail": tail(abs(dz), abs(rz)),
                     "year_95_pa": state.cycle.ranges(bz.real),
                     "year_disk_includes_zero": bool(np.percentile(abs(bz-dz), 95) >= abs(dz))}
            if k < 2:
                rotation = u[j,k]*u[i,k].conj()
                boot = boot_u[:,j,k]*boot_u[:,i,k].conj()
                stats["shortest_rotation_h"] = hours(rotation)
                stats["year_rotation_error_95_h"] = np.percentile(
                    abs(np.angle(boot*rotation.conj()))*PERIOD/(2*np.pi), 95)
            summary[name] = stats
        out[key] = {"components_pa": components, "timing": summary}
    return {"groups": groups, "changes": out, "year_draws": len(draws),
            "median_cells_in_draw": cells, "year_shifts": offsets.shape[1]}


def pressure_table(w, v):
    means = w @ v
    gap = means[:, 1]-means[:, 0]
    return {"shallow_pa": means[:,0].tolist(), "deep_pa": means[:,1].tolist(),
            "gap_pa": gap.tolist(), "change_pa": gap[-1]-gap[0]}


def count_changes(groups):
    """Count declines and changes of sign separately in an array of cell means."""
    first, last = groups[:, 0], groups[:, -1]
    return {"cells": len(groups), "declines": int((last < first).sum()),
            "positive_to_negative": int(((first > 0) & (last < 0)).sum())}


def agreement(p, response, centered, raw, stress, controls, shifts):
    """Post hoc consistency screen. Use one shift per year across all 72 checks."""
    _, dist = receivers.groups(p, receivers.THREE, np.ones(len(raw)))
    averages = (dist @ response).mean(axis=2)[p.cell_index, p.group % 2]
    reference = np.zeros(shifts.shape[1], dtype=int)
    tests = 0
    for kind, waves in (("catalog", response), ("fixed", averages)):
        for i in range(4):
            ids = slice(2*i, 2*i+2)
            values = receivers.project(waves[:, ids], centered[:, :, ids])
            rotated = np.take_along_axis(values, shifts, axis=1)
            m = (dist.reshape(-1, len(values)) @ rotated).reshape(p.size, 2, 3, -1)
            for pair, (a, b) in STEPS.items():
                delta = m[:, :, b]-m[:, :, a]
                for k, v in enumerate([delta[:, 0], delta[:, 1], delta[:, 1]-delta[:, 0]]):
                    common = np.maximum((v < 0).sum(axis=0), (v > 0).sum(axis=0))
                    if (kind, i, pair, k) == ("catalog", 0, "first_last", 1):
                        single = common
                    reference = np.maximum(reference, common)
                    tests += 1
    catalog = dist @ stress[:, 0].real
    deep = catalog[:, 1]
    delta = deep[:, 2]-deep[:, 0]
    score = max((delta < 0).sum(), (delta > 0).sum())
    counts = {"deep": count_changes(deep), "shallow": count_changes(catalog[:, 0]),
              "gap": count_changes(deep-catalog[:, 0]),
              "deep_unit": count_changes((dist @ unit(raw[:, 0]).real)[:, 1]),
              "deep_min_two": count_changes(deep[p.counts[:, [1,5]].min(axis=1) >= 2])}
    for key, v in controls.items():
        counts["deep_"+key] = count_changes((dist @ v.real)[:, 1])
    return {"counts": counts, "either_direction_tail": tail(score, single),
            "max_tests": tests, "max_tail": tail(score, reference),
            "range_pa": [delta.min(), delta.max()]}


def describe():
    p, d, response, centered, _, err = receivers.load()
    years = d.year[p.index]
    raw, stress, controls, delays, exact, origin_offset = clocks(p, d, response, centered)
    previous = json.loads(PREVIOUS.read_text())
    w = weights(p)
    shifts = receivers.rotations(years)
    result = timing(p, years, raw, stress, shifts)
    result["agreement"] = agreement(p, response, centered, raw, stress, controls, shifts)
    result.update({"period_h": PERIOD, "eras": previous["eras"], "events": len(years),
                   "plan_sha256": state.sha(PLAN), "previous_sha256": state.sha(PREVIOUS),
                   "regions": len(set(p.clusters)), "max_replay_error_pa": err,
                   "offset_min_median_max_seconds": origin_offset,
                   "min_event_amplitude_pa": abs(raw[:, 0]).min(),
                   "catalog": pressure_table(w, stress[:, 0].real),
                   "controls": {k: pressure_table(w, v.real) for k, v in controls.items()},
                   "lags": [{"hours": h, **pressure_table(w, exact[:, i].real)}
                            for i, h in enumerate(delays)]})
    reference = previous["components"]["catalog_M2"]
    if not (np.allclose(exact[:,0], stress[:,0], atol=1e-8, rtol=0)
            and np.allclose(result["catalog"]["gap_pa"], reference["gaps_pa"], atol=1e-7, rtol=0)
            and np.allclose(result["changes"]["first_last"]["timing"]["gap"]["year_95_pa"],
                            reference["year_95_pa"], atol=1e-6, rtol=0)
            and np.allclose(result["controls"]["fixed"]["gap_pa"],
                            previous["components"]["fixed_M2"]["gaps_pa"], atol=1e-7, rtol=0)):
        raise ValueError("M2 timing comparison drifted")
    ideal = projection(stress[:, :1], np.array(delays))
    result["max_lag_approximation_error_pa"] = abs((w @ (exact.real-ideal))).max()
    return result, p, years, raw, stress, shifts, d.track[p.index]


def run():
    if __package__:
        from . import loading_m2_models as models
    else:
        import loading_m2_models as models
    report, p, years, raw, stress, shifts, all_four = describe()
    phases = unit(raw)
    regional = p.clusters[p.cell_index]
    spatial, prediction = models.compare(p, phases, stress.real, regional, all_four)
    temporal, _ = models.compare(p, phases, stress.real, years, all_four)
    models.refit_shifts(p, phases, models.training(p, regional), shifts, spatial)
    report["additional_sha256"] = state.sha(state.STUDY / "m2-checks.md")
    report["validation"] = {"region": spatial, "year": temporal}
    report["cells"] = []
    previous = json.loads(PREVIOUS.read_text())
    gap = state.gap_by_cell(p, stress[:, 0].real)
    u = state.group_means(p, phases[:, 0].real)+1j*state.group_means(p, phases[:, 0].imag)
    components = state.group_means(p, stress[:, 0].real)
    groups = np.unique(p.clusters)
    for j, c in enumerate(previous["cells"]):
        if abs(gap[j, 2]-gap[j, 0]-c["component_changes_pa"]["catalog_M2"]) > 1e-7:
            raise ValueError("M2 cell changed")
        info = {"center": c["center"], "counts": c["counts"], "weight": c["weight"],
                "region": int(np.searchsorted(groups, p.clusters[j])),
                "gap_pa": gap[j].tolist(), "all_four_pa": c["catalog_pa"],
                "fitted_elsewhere_pa": {name: g[j].tolist() for name, g in prediction.items()}}
        for k, band in enumerate(BANDS):
            info[band] = {"mean_pa": components[j, k::2].tolist(),
                          "r": abs(u[j, k::2]).tolist(),
                          "phase_h": [hours(v) for v in u[j, k::2]]}
        report["cells"].append(info)
    return report


if __name__ == "__main__":
    print(json.dumps(run(), indent=2, sort_keys=True, allow_nan=False))
