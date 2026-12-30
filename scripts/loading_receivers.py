"""Are the catalog times still unusual for the same mix of receivers?

Use the previous eleven cells, with paired year shifts for all terms.
The local file holds response coefficients and astronomical phases.
Only publish aggregates.
"""
from itertools import combinations, product
import json

import numpy as np

if __package__:
    from . import loading_state as state
else:
    import loading_state as state

PLAN = state.STUDY / "receivers-plan.md"
PRIOR = state.STUDY / "state-results.json"
THREE = (0, 1, 2)
DRAWS = 9999


def load():
    _, d, p = state.inputs.panel()
    src = state.CACHE / "state-input.json"
    catalog = json.loads(src.read_text())["targets"]
    run = json.loads((state.CACHE / "receivers.json").read_text())
    if run["state_sha256"] != state.sha(src) or run["plan_sha256"] != state.sha(PLAN):
        raise ValueError("changed panel or plan")
    n = len(p.index)
    matches = np.zeros((n, n), dtype=bool)
    rows = run["targets"]
    for j, (event, record) in enumerate(zip(catalog, rows, strict=True)):
        if (abs(event["time"]-record["time"]) > 1e-8
                or event["year"] != d.year[p.index[j]]):
            raise ValueError("changed receiver order")
        matches[j, record["matches"]] = True
    if not matches.diagonal().all() or not np.array_equal(matches, matches.T):
        raise ValueError("inconsistent family matches")
    response = np.array([q["response"] for q in rows])
    times = np.array([q["times"] for q in rows])
    if response.shape != (n, 8) or times.shape != (n, 127, 8):
        raise ValueError("missing response or shift")
    times -= times.mean(axis=1, keepdims=True)
    error = abs(project(response, times)-d.track[p.index]).max()
    if not np.isfinite(error) or error > 1e-6:
        raise ValueError("failed to reproduce earlier centered tracks")
    return p, d, response, times, matches, error


def project(response, times):
    """Rows are dates. Columns alternate real and imaginary components."""
    return np.einsum("ik,ijk->ij", response, times)


def groups(p, eras, exposure):
    """Each row gives event weights for one cell, depth and era.

    Reweight within groups only. Remove cells missing any required group.
    """
    planes = np.arange(p.size)[:, None, None]*6 + np.arange(2)[None, :, None]
    wanted = planes + 2*np.array(eras)
    raw = (wanted[..., None] == p.code)*exposure
    counts = raw.sum(axis=-1)
    ok = counts.min(axis=(1, 2)) > 0
    return ok, raw[ok]/counts[ok, ..., None]


def standardize(response, times, cell, side, era, distribution):
    """Cross every time with all historical receivers in its cell and band.

    Matrix multiplication by mean coefficients gives the exact average
    of the individual crossed tracks because the stress is linear.
    """
    donors = (distribution @ response)[cell, side]
    own = donors[np.arange(len(cell)), era]
    same = project(own, times)
    fixed = project(donors.mean(axis=1), times)
    actual = project(response, times)
    return {"catalog": actual, "fixed": fixed, "mix": same-fixed, "pairing": actual-same,
            **{f"fixed_{k}": project(donors[:, k], times) for k in THREE}}


def participation(code, n, matches, eras):
    """Require all pairwise links within a tuple. Do not chain matches."""
    counts = np.zeros((n, 2), dtype=int)
    degree = np.zeros(len(code), dtype=int)
    pairs = tuple(combinations(range(len(eras)), 2))
    for i in range(n):
        for side in (0, 1):
            candidates = [np.flatnonzero(code == i*6+2*k+side) for k in eras]
            for ids in product(*candidates):
                if all(matches[ids[x], ids[y]] for x, y in pairs):
                    counts[i, side] += 1
                    degree[list(ids)] += 1
    return counts, degree


def reversal(g):
    return (g[:, 0] > 0) & (g[:, -1] < 0)


def summary(weights, draws, means):
    """Input shape is cells × 2 depth bands × selected eras."""
    gaps = means[:, 1]-means[:, 0]
    avg = weights @ gaps
    changes = state.change(gaps)
    leave = None
    if len(weights) > 1:
        loo = (weights @ changes - weights*changes)/(1.-weights)
        leave = [loo.min(), loo.max()]
    return {"shallow_pa": (weights @ means[:, 0]).tolist(),
            "deep_pa": (weights @ means[:, 1]).tolist(),
            "gaps_pa": avg.tolist(), "change_pa": avg[-1]-avg[0],
            "adjacent_pa": np.diff(avg).tolist(),
            "spatial_95_pa": state.cycle.ranges(draws @ changes) if draws is not None else None,
            "leave_cell_out_pa": leave, "reversals": int(reversal(gaps).sum())}


def rotations(year):
    """Share one shift per UTC year, including across cells and depths."""
    _, ids = np.unique(year, return_inverse=True)
    rng = np.random.default_rng(18347)
    return rng.integers(127, size=(ids.max()+1, DRAWS), dtype=np.uint8)[ids]


def shifted(track, contrast, offsets):
    return (contrast[:, None]*np.take_along_axis(track, offsets, axis=1)).sum(axis=0)


def phase_range(score, values):
    return {"central_95_pa": state.cycle.ranges(values),
            "two_sided_fraction": (1+int((abs(values) >= abs(score)).sum()))/(len(values)+1)}


def contrast(distribution, weights):
    delta = distribution[:, :, -1] - distribution[:, :, 0]
    return weights @ (delta[:, 1]-delta[:, 0])


def cross_checks(p, years, response, times, offsets, cells):
    ok, dist = groups(p, THREE, np.ones(len(years)))
    if not ok.all():
        raise ValueError("missing group from original panel")
    tracks = standardize(response, times, p.cell_index, p.group % 2, p.group//2, dist)
    err = abs(tracks["catalog"]-tracks["fixed"]-tracks["mix"]-tracks["pairing"]).max()
    if err > 1e-8:
        raise ValueError("the decomposition did not close")
    result = {}
    op = contrast(dist, p.weight)
    for label, track in tracks.items():
        means = dist @ track[:, 0]
        gaps = means[:, 1]-means[:, 0]
        stats = summary(p.weight, p.draws, means)
        stats["year_shifts"] = phase_range(stats["change_pa"], shifted(track, op, offsets))
        stats["rms_pa"] = (p.weight @ (dist @ np.sqrt(np.mean(track**2, axis=1))).reshape(
            p.size, -1)).reshape(2, 3).tolist()
        for c, row in zip(cells, gaps, strict=True):
            c[label+"_pa"] = row.tolist()
        result[label] = stats

    # The year check rebuilds both the donor pool and the recipient times.
    # Keep original relative weights among cells still represented.
    omitted = []
    for year in np.unique(years):
        keep, dist = groups(p, THREE, years != year)
        if not keep.any():
            continue
        weight = p.weight[keep]/p.weight[keep].sum()
        r = dist @ response
        t = dist @ times[:, 0]
        same = (r*t).sum(axis=-1)
        fixed = (r.mean(axis=2, keepdims=True)*t).sum(axis=-1)
        act = dist @ tracks["catalog"][:, 0]
        omitted.append({"year": int(year), "cells": int(keep.sum()),
                        **{k: weight @ state.change(x[:, 1]-x[:, 0]) for k, x in
                           (("catalog", act), ("fixed", fixed), ("mix", same-fixed),
                            ("pairing", act-same))}})
    for key in ("catalog", "fixed", "mix", "pairing"):
        x = [o[key] for o in omitted]
        result[key]["leave_year_out_pa"] = [min(x), max(x)]
    return result, err, tracks["catalog"], min(o["cells"] for o in omitted)


def match_check(p, matches, eras, track, offsets, cells):
    count, degree = participation(p.code, p.size, matches, eras)
    ok, matched = groups(p, eras, degree > 0)
    if not np.array_equal(ok, count.min(axis=1) > 0):
        raise ValueError("match coverage disagrees")
    if eras == THREE:
        for i, c in enumerate(cells):
            c["triplets"] = count[i].tolist()
            c["participating"] = np.bincount(p.group[(p.cell_index == i) & (degree > 0)],
                                               minlength=6).tolist()
    if not ok.any():
        return {"cells": 0, "eras": eras}
    _, tuples = groups(p, eras, degree)
    _, raw = groups(p, eras, np.ones(len(degree)))
    base = raw[ok]
    w = p.weight[ok]/p.weight[ok].sum()
    clusters = p.clusters[ok]
    draws = state.cycle.bootstrap(clusters, w) if len(set(clusters)) > 1 else None
    out = {"cells": int(ok.sum()), "eras": eras, "regions": len(set(clusters)),
           "centers": [c["center"] for i, c in enumerate(cells) if ok[i]],
           "original_weight": p.weight[ok].sum(), "tuples_by_depth": count[ok].sum(axis=0).tolist(),
           "events_before": int((base > 0).sum()), "events_after": int((matched > 0).sum()),
           "matched_by_depth_era": (matched > 0).sum(axis=(0, 3)).tolist()}
    for label, dist in (("before", base), ("matched", matched), ("equal_tuples", tuples),
                        ("matched_minus_before", matched-base)):
        means = dist @ track[:, 0]
        info = summary(w, draws, means)
        info["year_shifts"] = phase_range(info["change_pa"], shifted(track, contrast(dist, w), offsets))
        out[label] = info
        if eras == THREE and label == "matched":
            for j, i in enumerate(np.flatnonzero(ok)):
                cells[i]["matched_pa"] = (means[j, 1]-means[j, 0]).tolist()
    return out


def year_check(p, years, response, times, actual):
    """Rebuild recipient counts, donor means and cell weights in each draw."""
    years_used, inverse = np.unique(years, return_inverse=True)
    rng = np.random.default_rng(29173)
    copies = np.zeros((state.cycle.DRAWS, len(years_used)))
    for which in (years_used < 2000, (years_used >= 2000) & (years_used < 2014), years_used >= 2014):
        m = which.sum()
        copies[:, which] = rng.multinomial(m, np.ones(m)/m, len(copies))
    # Average at observed dates only. Repeated years count on both sides.
    cells = []
    weights = []
    for i in range(p.size):
        raw = np.stack([p.code == 6*i+j for j in range(6)])
        mask = p.cell_index == i
        x = copies[:, inverse[mask]][:, None, :]*raw[None, :, mask]
        count = x.sum(axis=2)
        w = (count.min(axis=1) > 0)/(1./np.maximum(count, 1.)).sum(axis=1)
        x /= np.maximum(count, 1.)[:, :, None]
        donors = x @ response[mask]
        clocks = x @ times[mask, 0]
        fixed = donors.reshape(len(x), 3, 2, -1).mean(axis=1)
        pooled = np.tile(fixed, (1, 3, 1))
        same = (donors*clocks).sum(axis=2)
        uniform = (pooled*clocks).sum(axis=2)
        recorded = x @ actual[mask, 0]
        effects = np.stack([q @ p.sign for q in (recorded, uniform, same-uniform, recorded-same)])
        cells.append(effects*w)
        weights.append(w)
    support = np.stack(weights)
    valid = support.sum(axis=0) > 0
    result = np.sum(cells, axis=0)[:, valid]/support[:, valid].sum(axis=0)
    return {"draws": int(valid.sum()), "median_cells": float(np.median((support > 0).sum(axis=0))),
            "year_95_pa": {k: state.cycle.ranges(row) for k, row in
                           zip(("catalog", "fixed", "mix", "pairing"), result)}}


def harmonics(p, years, response, times, offsets, split, cells):
    """Post hoc decomposition. Keep the same random phase for all eight tests."""
    _, dist = groups(p, THREE, np.ones(len(p.index)))
    op = contrast(dist, p.weight)
    fixed = (dist @ response).mean(axis=2)[p.cell_index, p.group % 2]
    scores = {}
    draws = {}
    years_by_band = {}
    for label, waves in (("catalog", response), ("fixed", fixed)):
        subtotal = np.zeros(3)
        for i, name in enumerate(("M2", "S2", "K1", "O1")):
            band = slice(2*i, 2*i+2)
            track = project(waves[:, band], times[:, :, band])
            depth = dist @ track[:, 0]
            by_cell = depth[:, 1]-depth[:, 0]
            gaps = p.weight @ by_cell
            if label == "catalog":
                years_by_band[name] = year_check(p, years, waves[:, band], times[:, :, band], track)
            key = label+"_"+name
            subtotal += gaps
            scores[key] = {"gaps_pa": gaps.tolist(), "change_pa": gaps[-1]-gaps[0]}
            changes = state.change(by_cell)
            for j, c in enumerate(cells):
                c.setdefault("component_changes_pa", {})[key] = changes[j]
            leave = (p.weight @ changes - p.weight*changes)/(1.-p.weight)
            scores[key]["leave_cell_out_pa"] = [leave.min(), leave.max()]
            scores[key]["year_95_pa"] = years_by_band[name]["year_95_pa"][label]
            scores[key]["shallow_deep_change_pa"] = (p.weight @ (depth[:, :, -1]-depth[:, :, 0])).tolist()
            draws[key] = shifted(track, op, offsets)
        if not np.allclose(subtotal, split[label]["gaps_pa"], atol=1e-7, rtol=0.):
            raise ValueError("harmonics did not reproduce total")
    sd = {k: v.std() for k, v in draws.items()}
    largest = np.max([abs(v)/sd[k] for k, v in draws.items()], axis=0)
    for key, val in scores.items():
        val["year_shifts"] = phase_range(val["change_pa"], draws[key])
        val["shift_sd_pa"] = sd[key]
        val["max_of_eight_fraction"] = (1+int((largest >= abs(val["change_pa"])/sd[key]).sum()))/(len(largest)+1)
    return scores


def run():
    p, d, response, times, matches, error = load()
    years = d.year[p.index]
    previous = json.loads(PRIOR.read_text())
    cells = [{"center": c["center"], "counts": c["counts"], "weight": c["weight"]}
             for c in previous["cells"]]
    offsets = rotations(years)
    split, closure, track, minimum = cross_checks(p, years, response, times, offsets, cells)
    for i, c in enumerate(previous["cells"]):
        if (not np.allclose(c["actual_pa"], cells[i]["catalog_pa"], atol=1e-7, rtol=0.)
                or abs(p.weight[i]-c["weight"]) > 1e-12
                or c["counts"] != p.counts[i].tolist()):
            raise ValueError("failed to replay the eleven locations")
    screens = {"".join(map(str, eras)): match_check(p, matches, eras, track, offsets, cells)
               for eras in [THREE, *combinations(THREE, 2)]}
    years_check = year_check(p, years, response, times, track)
    if not np.allclose(years_check["year_95_pa"]["catalog"], p.years(d, d.y)["year_95"],
                       atol=1e-6, rtol=0.):
        raise ValueError("year resampling did not replay")
    return {"plan_sha256": state.sha(PLAN), "state_sha256": state.sha(PRIOR),
            "post_hoc_sha256": state.sha(state.STUDY / "receivers-checks.md"),
            "year_check": years_check, "components": harmonics(p, years, response, times, offsets, split, cells),
            "eras": previous["eras"], "events": len(years), "regions": len(set(p.clusters)),
            "phase_draws": DRAWS, "max_replay_error_pa": error, "max_closure_error_pa": closure,
            "min_cells_omitting_year": minimum, "split": split, "screens": screens, "cells": cells}


if __name__ == "__main__":
    print(json.dumps(run(), indent=2, sort_keys=True, allow_nan=False))
