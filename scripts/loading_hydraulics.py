"""Hydraulic transfer across M2, S2, K1 and O1 in the eleven fixed cells."""
from collections import Counter
import json
from types import SimpleNamespace

import numpy as np

if __package__:
    from . import loading_state as state, loading_receivers as receivers
    from . import loading_m2 as m2, loading_m2_models as models
else:
    import loading_state as state, loading_receivers as receivers
    import loading_m2 as m2, loading_m2_models as models

NAMES = ("M2", "S2", "K1", "O1")
BAND = {"half_width_m": 1., "storage_pa": 3.e-10, "eta_pa_s": 1.e-3, "k0_m2": 3.e-17}
PLAN = state.STUDY/"hydraulics-plan.md"
PREVIOUS = state.STUDY/"m2-results.json"
INPUT = state.CACHE/"hydraulic-input.json"
SIM = state.CACHE/"hydraulics-simulation.json"
LAWS = ("weak", "strong", "normal")
PERMEABILITY = 10.**np.arange(-20., -13.)
COMPRESSION = np.array([10., 2., 50.])*1.e6


def skin(period_h, diffusivity):
    """E-folding length in m for a uniform half-space pressure boundary."""
    if np.any(np.asarray(diffusivity) <= 0.) or np.any(np.asarray(period_h) <= 0.):
        raise ValueError("expected positive periods and diffusivities")
    return np.sqrt(np.asarray(period_h)*3600.*diffusivity/np.pi)


def transfer(period_h, k, band=BAND):
    """Midplane pressure response to a wall oscillation, exp(+iωt)."""
    d = np.asarray(k)/(band["eta_pa_s"]*band["storage_pa"])
    x = band["half_width_m"]/skin(period_h, d)
    # sech((1+i)x) without overflow when the permeability tends to zero.
    v = np.exp(-(1.+1j)*x)
    return 2.*v/(1.+v**2)


def local_pressure(host, undrained, h):
    return undrained + (host-undrained)*h


def forcing(x, law, k, host_index=3):
    wall = x.host[:, host_index]
    if law == "normal":
        source = -x.normal
    else:
        source = -{"strong": .8, "weak": .2}[law]*x.mean
    core = local_pressure(wall, source, transfer(x.period, k))
    return x.shear + x.mu*(x.normal + core)


def read_inputs():
    p, d, response, times, _, _ = receivers.load()
    raw = json.loads(INPUT.read_text())
    panel = state.CACHE/"state-input.json"
    if (raw["state_sha256"] != state.sha(panel) or raw["diffusivities_m2_s"] != [.001,.01,.1,1.,10.]
            or raw["friction"] != .6 or raw["skempton"] != .5):
        raise ValueError("unexpected host settings or target panel")
    source = json.loads(panel.read_text())["targets"]
    rows = raw["targets"]
    for a, b in zip(source, rows, strict=True):
        if abs(a["time"]-b["time"]) > 1.e-8 or a["year"] != b["year"]:
            raise ValueError("reordered hydraulic receivers")
    def field(name):
        return m2.complex_pair([q[name+"_pa"] for q in rows])
    host = -.5*field("mean")[:, None, :]+field("correction")
    original = m2.complex_pair(response.reshape(-1,4,2)).conj()
    calculated = field("shear")+.6*(field("normal")+host[:,3])
    error = abs(original-calculated).max()
    if not np.isfinite(error) or error > 1e-7:
        raise ValueError("failed to replay original transfer")
    clock = m2.complex_pair(times.reshape(len(rows), 127, 4, 2))
    observed = original[:,None,:]*clock
    if not np.allclose(observed.real.sum(axis=2), d.track[p.index], rtol=0., atol=1.e-6):
        raise ValueError("failed to replay four-wave tracks")
    raw_clock = np.array([q["times"] for q in json.loads((state.CACHE/"receivers.json").read_text())["targets"]])
    u = m2.unit(original[:,None,:]*m2.complex_pair(raw_clock.reshape(clock.shape+(2,))))
    return SimpleNamespace(p=p, years=d.year[p.index], shear=field("shear"), normal=field("normal"),
                           mean=field("mean"), correction=field("correction"), host=host,
                           solid=np.array([q["solid_km"] for q in rows]), original=original, z=observed,
                           unit=u, mu=raw["friction"], period=np.array(raw["periods_h"]), clock=clock,
                           mask=p.group % 2 == 1, w=m2.weights(p), error=error,
                           diffusivity=raw["diffusivities_m2_s"], times=np.array([a["time"] for a in rows]))


def phase_summary(x, coefficient):
    """Positive lag means the modified local stress peaks later."""
    ratio = coefficient/x.original
    out = {}
    for label, keep in (("deep", x.mask), ("shallow", ~x.mask)):
        r = ratio[keep]
        out[label] = {"past_quarter_cycle": (r.real < 0.).sum(axis=0).tolist(),
                      "past_quarter_above_100_pa": ((r.real < 0.) & (abs(x.original[keep]) >= 100.)
                                                     & (abs(coefficient[keep]) >= 100.)).sum(axis=0).tolist(),
                      "median_abs_lag_h": np.median(abs(np.angle(r))*x.period/(2*np.pi), axis=0).tolist(),
                      "p95_abs_lag_h": np.percentile(abs(np.angle(r))*x.period/(2*np.pi), 95, axis=0).tolist(),
                      "median_gain": np.median(abs(r), axis=0).tolist(),
                      "median_abs_delta_pa": np.median(abs(coefficient[keep]-x.original[keep]), axis=0).tolist()}
    return out


def physical_checks(x, previous):
    host = {}
    for j, d in enumerate(x.diffusivity):
        length = skin(x.period, d)
        peak = abs(x.correction[:, j])
        cfs = x.shear+x.mu*(x.normal+x.host[:,j])
        host[str(d)] = {"skin_m": length.tolist(), "peak_deep_correction_pa": peak[x.mask].max(axis=0).tolist(),
                        "peak_shallow_correction_pa": peak[~x.mask].max(axis=0).tolist(),
                        "deep_min_skin_lengths": (x.solid[x.mask].min()*1000./length).tolist(),
                        "phase": phase_summary(x, cfs)}
    # Half-space boundary path whose added M2 phase is the earlier apparent shift.
    hours = previous["changes"]["first_last"]["timing"]["deep"]["shortest_rotation_h"]
    path = hours*2*np.pi/x.period[0]*np.sqrt(x.period[0]/x.period)
    h = transfer(x.period, BAND["k0_m2"])
    baseline = forcing(x, "strong", BAND["k0_m2"])
    normal = forcing(x, "normal", BAND["k0_m2"])
    envelope = {}
    for law in LAWS:
        cases = np.array([forcing(x, law, k) for k in PERMEABILITY])
        # Can any two sampled permeabilities put the same receiver more than
        # a quarter cycle apart? Keep the source law and all mechanics fixed.
        product = (cases[:,None]*cases[None,:].conj()).real
        large = abs(cases) >= 100.
        envelope[law] = {"any_pair_past_quarter_deep": (product < 0.).any(axis=(0,1))[x.mask].sum(axis=0).tolist(),
                         "both_above_100_pa_deep": ((product < 0.) & large[:,None] & large[None,:]).any(
                             axis=(0,1))[x.mask].sum(axis=0).tolist(),
                         "by_k": [phase_summary(x, c) for c in cases]}
    return {"host": host, "permeability_m2": PERMEABILITY.tolist(), "scan": envelope,
            "reference": phase_summary(x, baseline), "normal": phase_summary(x, normal),
            "band_gain": abs(h).tolist(), "band_delay_h": (-np.angle(h)*x.period/(2*np.pi)).tolist(),
            "half_space": {"delay_h": (path*x.period/(2*np.pi)).tolist(),
                           "gain": np.exp(-path).tolist(), "degrees": np.degrees(path).tolist()}}


def aggregate(x, y):
    """Real and imaginary parts of the original stresses under new timing weights."""
    p = x.p
    means = np.einsum("edn,nj->edj", x.w, y)
    y = np.column_stack((y, y.sum(axis=1)))
    cells = np.stack([state.gap_by_cell(p, q) for q in y.real.T])
    return means, cells


def describe_tracks(x, values, base):
    # Each comparison uses the exact same locations, mechanisms and outcome.
    means, cells = aggregate(x, values)
    _, observed = aggregate(x, x.z[:,0])
    out = {}
    for i, name in enumerate((*NAMES, "total")):
        g = cells[i]
        v = state.weighted(x.p, g)
        if base is not None:
            v.update({"switches": models.switches(observed[i], g),
                      "error": state.error(x.p, state.change(observed[i]), state.change(g), state.change(base[i]))})
        if i < 4:
            v.update({"shallow_pa": means[:,0,i].real.tolist(), "deep_pa": means[:,1,i].real.tolist(),
                      "deep_quadrature_pa": means[:,1,i].imag.tolist()})
        out[name] = v
    return out


def phase_means(x, z):
    means = np.einsum("edn,nj->edj", x.w, z)
    out = {}
    for j, name in enumerate(NAMES):
        data = {}
        for i, band in enumerate(("shallow","deep")):
            v = means[:, i, j]
            hours = lambda a: m2.hours(a)*x.period[j]/m2.PERIOD if abs(a)>1.e-12 else None
            data[band] = {"r": abs(v).tolist(), "phase_h": [hours(a) for a in v],
                          "rotation_h": hours(v[-1]*v[0].conj())}
        out[name] = data
    return out


def expectation(x, log_weight):
    return np.einsum("nt,ntj->nj", np.exp(log_weight), x.z)


def compare_rates(x, logs, old):
    lw, ld = logs
    wet, dry = expectation(x, lw), expectation(x, ld)
    extra = wet-dry
    preference = np.einsum("nt,ntj->nj", np.exp(lw)-np.exp(ld), x.unit)
    old_mean = expectation(x, old)
    _, ref = aggregate(x, old_mean)
    out = {"with": describe_tracks(x, wet, ref),
           "without": describe_tracks(x, dry, ref),
           "tidal_increment": describe_tracks(x, extra, np.zeros_like(ref)),
           "expected_phases": phase_summary_for_rates(x, lw),
           "tidal_unit_phases": phase_means(x, preference),
           "log_vs_no_ocean": state.timing_log(x.p, lw[:,0]-ld[:,0]),
           "log_vs_previous": state.timing_log(x.p, lw[:,0]-old[:,0]),
           "max_preference_change_pa": abs((wet-old_mean).sum(axis=1).real).max()}
    return out


def chronological(x):
    sim = json.loads(SIM.read_text())
    previous = json.loads((state.CACHE/"state-simulation.json").read_text())
    if (sim["input_sha256"] != state.sha(INPUT) or sim["plan_sha256"] != state.sha(PLAN)
            or previous["input_sha256"] != state.sha(state.CACHE/"state-input.json")
            or (sim["k0"],sim["storage"],sim["eta"],sim["half_width"],sim["local_b"])
            != (BAND["k0_m2"],BAND["storage_pa"],BAND["eta_pa_s"],BAND["half_width_m"],.8)):
        raise ValueError("stale histories")
    for t, a, b in zip(x.times, sim["targets"], previous["targets"], strict=True):
        if abs(t-a["time"]) > 1.e-8 or abs(t-b["time"]) > 1.e-8:
            raise ValueError("reordered simulation")

    def rates(rows, key):
        out = []
        for field in ("with", "without"):
            v = np.array([r["cases"][key][field] for r in rows])
            if v.shape != x.z.shape[:2] or not np.isfinite(v).all():
                raise ValueError("incomplete timing rates")
            out.append(state.log_weights(v))
        return out

    prior = rates(previous["targets"], "full")
    paired = {"prior": prior}
    diagnostics = {}
    for k in sim["targets"][0]["cases"]:
        paired[k] = rates(sim["targets"], k)
        v = [q["cases"][k] for q in sim["targets"]]
        diagnostics[k] = {key: np.percentile([z[key] for z in v], [0,50,100]).tolist()
                          for key in ("min_k","max_k","min_n_pa","max_n_pa","peak_sample_difference_pa")}
    results = {k: compare_rates(x, v, prior[0]) for k, v in paired.items()}
    if abs(results["prior"]["with"]["total"]["change_pa"]-
           json.loads((state.STUDY/"state-results.json").read_text())["cases"]["full"]["change_pa"]) > 1e-7:
        raise ValueError("original fault model did not replay")
    reference = results["full"]["with"]
    checks = {}
    for k in ("fixed_k","half_hour","more_modes"):
        checks[k] = {name: results[k]["with"][name]["change_pa"]-v["change_pa"]
                     for name,v in reference.items()}
        checks[k]["max_event_pa"] = abs((expectation(x, paired[k][0])-expectation(
            x, paired["full"][0])).sum(axis=1).real).max()
    return results, diagnostics, checks, paired


def uncertainty(x):
    previous = json.loads((state.STUDY/"receivers-results.json").read_text())
    draws, med = m2.year_means(x.p, x.years, np.hstack((x.unit[:,0], x.z[:,0])))
    u, z = draws[..., :4], draws[..., 4:]
    means = np.einsum("edn,nj->edj", x.w, x.unit[:,0])
    out = {}
    for j, label in enumerate(NAMES):
        gap = z[:,:,1,j]-z[:,:,0,j]
        interval = state.cycle.ranges(gap[:,2].real-gap[:,0].real)
        ref = previous["components"]["catalog_"+label]
        actual = x.w @ x.z[:,0,j].real
        if (not np.allclose(interval, ref["year_95_pa"], atol=1e-6, rtol=0.) or
                not np.allclose(actual[:,1]-actual[:,0], ref["gaps_pa"], atol=1e-6, rtol=0.)):
            raise ValueError("constituent or year resample changed")
        deep = means[:,1,j]
        radius = np.percentile(abs(u[:,:,1,j]-deep), 95, axis=0)
        errors = np.angle(u[:,2,1,j]*u[:,0,1,j].conj()*deep[0]*deep[2].conj())
        out[label] = {"year_95_pa": interval, "median_cells": med,
                      "deep_year_disk_includes_zero": (radius >= abs(deep)).tolist(),
                      "deep_rotation_error_95_h": np.percentile(abs(errors),95)*x.period[j]/(2*np.pi)}
    return out


def physical(x):
    previous = json.loads(PREVIOUS.read_text())
    comparisons, diag, checks, paired = chronological(x)
    _, obs = aggregate(x, x.z[:,0])
    actual = describe_tracks(x, x.z[:,0], None)
    years = uncertainty(x)
    phases = phase_means(x, x.unit[:,0])
    if abs(phases["M2"]["deep"]["rotation_h"]-
           previous["changes"]["first_last"]["timing"]["deep"]["shortest_rotation_h"]) > 1e-6:
        raise ValueError("M2 phase did not replay")
    cases = comparisons["full"]["with"]
    records = [{"name":name, "period_h":x.period[i], "observed_pa":actual[name]["change_pa"],
                "predicted_pa":cases[name]["change_pa"], **years[name]}
               for i, name in enumerate(NAMES)]
    expected = expectation(x, paired["full"][0])
    _, est = aggregate(x, expected)
    deep = deep_by_cell(x, x.z[:,0])
    full = deep_by_cell(x, expected)
    cells = []
    for i, row in enumerate(previous["cells"]):
        if (not np.allclose(obs[0,i], row["gap_pa"], atol=1e-7, rtol=0.)
                or not np.allclose(obs[4,i], row["all_four_pa"], atol=1e-7, rtol=0.)):
            raise ValueError("original cell changed")
        cells.append({"center":row["center"], "weight":row["weight"], "counts":row["counts"],
                      "observed_pa":obs[:,i].tolist(), "predicted_pa":est[:,i].tolist(),
                      "deep_m2_pa":deep[i].tolist(), "predicted_deep_m2_pa":full[i].tolist()})
    return {"plan_sha256":state.sha(PLAN), "m2_sha256":state.sha(PREVIOUS),
            "events":len(x.times), "eras":previous["eras"], "cells":cells,
            "counts":x.p.counts.sum(axis=0).tolist(), "band":BAND, "max_replay_error_pa":x.error,
            "frequencies":records, "observed":actual, "observed_phases":phases,
            "time_domain":comparisons, "min_median_max":diag, "checks":checks,
            "deep_m2":deep_comparison(x, expected),
            "finite_sample":{name:sample_phases(x, lw)
                             for name, lw in zip(("with","without"), paired["full"], strict=True)},
            "transfer":physical_checks(x, previous)}


def sample_phases(x, lw):
    """Draw one calendar time per event, jointly across the four tides."""
    rng = np.random.default_rng(5143)
    endpoint = x.w[[0,2],1]
    contrast = x.w[2,1]-x.w[2,0]-x.w[0,1]+x.w[0,0]
    u = np.zeros((2,state.DRAWS), dtype=complex)
    gap = np.zeros((2,state.DRAWS))
    for i, row in enumerate(np.exp(lw)):
        if contrast[i] == 0.:
            continue
        cdf = np.cumsum(row)
        cdf[-1] = 1.
        indices = np.searchsorted(cdf, rng.random(state.DRAWS), side="right")
        u += endpoint[:,i,None]*x.unit[i,indices,0]
        stress = x.z[i,indices].real
        gap[0] += contrast[i]*stress[:,0]
        gap[1] += contrast[i]*stress.sum(axis=1)
    actual = endpoint @ x.unit[:,0,0]
    rotation = lambda a: abs(np.angle(a[1]*a[0].conj()))
    return {"draws":state.DRAWS, "m2_95_pa":state.cycle.ranges(gap[0]),
            "total_95_pa":state.cycle.ranges(gap[1]),
            "deep_m2_rotation_tail":m2.tail(rotation(actual), rotation(u)),
            "deep_m2_vector_change":abs(actual[1]-actual[0]),
            "deep_m2_vector_tail":m2.tail(abs(actual[1]-actual[0]), abs(u[1]-u[0]))}


def phase_summary_for_rates(x, lw):
    return phase_means(x, np.einsum("nt,ntj->nj", np.exp(lw), x.unit))


def deep_by_cell(x, values):
    return state.group_means(x.p, values[:,0].real)[:,1::2]


def deep_comparison(x, fit):
    actual = deep_by_cell(x, x.z[:,0])
    modeled = deep_by_cell(x, fit)
    return {"switches":models.switches(actual, modeled),
            "actual_declines":int((state.change(actual) < 0.).sum()),
            "modeled_declines":int((state.change(modeled) < 0.).sum())}


def grid(x):
    """Fixed harmonic responses and a short-period direct friction effect."""
    parameters, m2_only, joint, omitted = [], [], [], []
    host = np.stack([state.log_weights(x.z.real.sum(axis=2)/(.01*n)) for n in COMPRESSION], axis=1)
    for law in LAWS:
        for k in PERMEABILITY:
            c = forcing(x, law, k)
            projected = (x.clock*c[:, None, :]).real
            for n in COMPRESSION:
                parameters.append({"law":law, "k_m2":k, "compression_mpa":n/1.e6})
                rate = projected/(.01*n)
                total = rate.sum(axis=2)
                m2_only.append(state.log_weights(rate[:,:,0]))
                joint.append(state.log_weights(total))
                omitted.append(state.log_weights(total[:,:,None]-rate))
    return parameters, np.stack(m2_only, axis=1), np.stack(joint, axis=1), host, np.stack(omitted, axis=1)


def select(design, group, m2_logs, times):
    """Choose on M2 in other regions for each depth, era and sampled calendar."""
    train, inverse, _, _ = design
    events, cases, _ = m2_logs.shape
    y = m2_logs[np.arange(events)[:,None,None], np.arange(cases)[None,:,None], times[:,None,:]]
    scores = train.reshape(-1, events) @ y.reshape(events, -1)
    winners = scores.reshape(len(train), 6, cases, -1).argmax(axis=2)
    return winners[inverse, group], winners


def feasible(x, logs):
    """Extrema if the grid could be chosen with knowledge of the outcome."""
    expected = np.einsum("nct,ntj->ncj", np.exp(logs), x.z.real)
    expected = np.concatenate((expected, expected.sum(axis=2, keepdims=True)), axis=2)
    grouped = np.einsum("edn,ncj->edcj", x.w, expected)
    signed = grouped[[0,2]] * np.array([[1.,-1.],[-1.,1.]])[:,:,None,None]
    contrast = x.w[2,1]-x.w[2,0]-x.w[0,1]+x.w[0,0]
    separate = contrast[:,None,None]*expected
    return {label: {"by_group_pa":[f(signed[...,j], axis=2).sum() for f in (np.min, np.max)],
                    "by_event_pa":[f(separate[...,j], axis=1).sum() for f in (np.min, np.max)]}
            for j,label in enumerate((*NAMES, "total"))}


def directions(x, logs):
    """How far can the deep mean phase move? Include the original time grid."""
    unit = np.einsum("nct,ntj->ncj", np.exp(logs), x.unit)
    vectors = np.einsum("en,ncj->ecj", x.w[:,1], unit)
    separation = abs(np.angle(vectors[2,None,:,:]*vectors[0,:,None,:].conj()))
    return {label:{"min_real":vectors[:,:,j].real.min(axis=1).tolist(),
                   "max_r":abs(vectors[:,:,j]).max(axis=1).tolist(),
                   "max_rotation_h":separation[:,:,j].max()*x.period[j]/(2*np.pi)}
            for j,label in enumerate(NAMES)}


def frequency_check(x):
    p = x.p
    parameters, single, joint, host, omitted = grid(x)
    design = models.training(p, p.clusters[p.cell_index])
    shifts = receivers.rotations(x.years)[:, :state.cycle.DRAWS]
    # Calendar zero is the actual time. Every other column is a common
    # year shift, refitted from scratch with exactly the same blocks.
    times = np.column_stack((np.zeros(len(p.index), dtype=int), shifts))
    ev = np.arange(len(p.index))
    selections, host_selections = [], []
    host_m2 = np.stack([state.log_weights(x.z.real[:,:,0]/(.01*n)) for n in COMPRESSION], axis=1)
    for offset in range(0, times.shape[1], 64):
        selected, winners = select(design, p.group, single, times[:,offset:offset+64])
        if offset == 0:
            folds = winners[:,:,0]
        selections.append(selected)
        host_selections.append(select(design, p.group, host_m2, times[:,offset:offset+64])[0])
    picks = np.hstack(selections)
    # Compression is the fastest-changing index in the grid.
    matched = picks % len(COMPRESSION)
    idx = (ev[:,None], picks, times)
    full = joint[idx]
    base = host[ev[:,None], matched, times]
    diff = {"all_vs_m2":full-single[idx], "all_vs_host":full-base,
            "all_vs_refitted_host":full-host[ev[:,None], np.hstack(host_selections), times],
            "m2_vs_uniform":single[idx]+np.log(single.shape[2]),
            "all_vs_uniform":full+np.log(single.shape[2])}
    for j, name in enumerate(NAMES):
        diff["adding_"+name] = full-omitted[idx+(j,)]
    weight = x.w.mean(axis=(0,1))
    scores = {}
    for name, v in diff.items():
        report = state.timing_log(p, v[:,0])
        null = weight @ v[:,1:]
        region = state.group_means(p, v[:,0]).mean(axis=1)
        means = [np.average(region[p.clusters == f], weights=p.weight[p.clusters == f]) for f in design[2]]
        scores[name] = {**report, "regional_nats":means, "regions_improved":int((np.array(means)>0).sum()),
                        "refit_shifts":{"draws":len(null), "central_95":state.cycle.ranges(null),
                                        "upper_tail":(1+int((null>=report["balanced_nats"]).sum()))/(len(null)+1)}}
    fit = expectation(x, joint[ev,picks[:,0]])
    reference = expectation(x, host[ev,matched[:,0]])
    _, cells = aggregate(x, reference)
    _, fitted_cells = aggregate(x, fit)
    return {"n_candidates":len(parameters), "folds":len(folds), "training_cells":design[3],
            "selected":[[parameters[i] for i in row] for row in folds],
            "law_counts":dict(Counter(parameters[i]["law"] for i in folds.ravel())),
            "cell_fold":np.searchsorted(design[2], p.clusters).tolist(),
            "cell_gaps_pa":fitted_cells.transpose(1,0,2).tolist(),
            "cell_deep_m2_pa":deep_by_cell(x, fit).tolist(), "deep_m2":deep_comparison(x, fit),
            "expected_phases":phase_summary_for_rates(x, joint[ev,picks[:,0]]),
            "phase_bounds":directions(x, joint),
            "scores":scores, "with":describe_tracks(x, fit, cells),
            "m2_only":describe_tracks(x, expectation(x, single[ev,picks[:,0]]), cells),
            "matched_host":describe_tracks(x, reference, np.zeros_like(cells)),
            "feasible":feasible(x, joint)}


def run():
    x = read_inputs()
    result = physical(x)
    result["frequency_check"] = frequency_check(x)
    return result


if __name__ == "__main__":
    print(json.dumps(run(), indent=2, sort_keys=True, allow_nan=False))
