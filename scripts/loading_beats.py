"""Spring–neap interference and nonlinear response on the original panel."""
import json

import numpy as np

if __package__:
    from . import loading_hydraulics as hydro, loading_m2 as m2, loading_state as state
else:
    import loading_hydraulics as hydro, loading_m2 as m2, loading_state as state

PLAN = state.STUDY/"beats-plan.md"
PREVIOUS = state.STUDY/"hydraulics-results.json"
SIM = state.CACHE/"beats-simulation.json"
WAVES = hydro.NAMES
HALVES = ("reinforcing", "opposing")


def clocks(x):
    """Restore the uncentered oscillations, including the nodal factors."""
    rows = json.loads((state.CACHE/"receivers.json").read_text())["targets"]
    sky = m2.complex_pair(np.array([r["times"] for r in rows]).reshape(x.z.shape+(2,)))
    raw = sky*x.original[:,None,:]
    if not np.allclose(raw-raw.mean(axis=1, keepdims=True), x.z, atol=1.e-7, rtol=0.):
        raise ValueError("changed loading harmonics")
    return raw, sky


def interference(m, s):
    """cos(relative phase) and the modulation fraction of squared amplitude."""
    cross = s*m.conj()
    return m2.unit(cross), 2.*abs(cross)/(abs(m)**2+abs(s)**2)


def partition(share, reinforcing, opposing):
    """Symmetric first-to-last decomposition, averaging both replacement orders."""
    contrast = reinforcing-opposing
    mix = (share[...,2]-share[...,0])*(contrast[...,2]+contrast[...,0])*.5
    avg = (share[...,2]+share[...,0])*.5
    within = avg*(reinforcing[...,2]-reinforcing[...,0])+(1.-avg)*(opposing[...,2]-opposing[...,0])
    return mix, within


def paired_half(x, d, keep):
    """Use only locations represented in this half at both endpoints."""
    p = x.p
    mask = keep & (p.group % 2 == d)
    count = state.group_means(p,mask.astype(float))[:,d::2]
    sums = state.group_means(p,mask*x.z[:,0,0].real)[:,d::2]
    ok = count[:,[0,2]].min(axis=1)>0.
    if not ok.any():
        return {"cells":0}
    means = sums[ok][:,[0,2]]/count[ok][:,[0,2]]
    first,last = np.average(means, axis=0, weights=p.weight[ok])
    return {"cells":int(ok.sum()),"first_pa":first,"last_pa":last,"change_pa":last-first,
            "declines":int((means[:,1]<means[:,0]).sum())}


def split(x, beat):
    """Keep original event weights, renormalizing within each displayed half."""
    positive = beat.real >= 0.
    hit = positive[:,0]
    z = x.z[:,0,0].real
    arrow = x.unit[:,0,0]
    # Joint year draws retain the changing support of both halves.
    fields = np.column_stack((z, hit, z*hit, arrow, arrow*hit))
    years, med = m2.year_means(x.p, x.years, fields)
    vectors_year = years[:,:,:,3:]
    years = years[:,:,:,:3].real
    out = {"median_year_cells":med}
    stats = []
    for d, label in enumerate(("shallow", "deep")):
        w = x.w[:,d]
        rec = {"reference_share":(w @ positive.mean(axis=1)).tolist()}
        vectors = []
        for kind, keep in zip(("all", *HALVES), (np.ones_like(hit),hit,~hit), strict=True):
            subset = w*keep
            counts = (subset > 0.).sum(axis=1)
            weights = subset/subset.sum(axis=1, keepdims=True)
            unit = weights @ arrow
            vectors.append(unit)
            mean = weights @ z
            rec[kind] = {"counts":counts.tolist(), "means_pa":mean.tolist(),
                         "cells":[len(np.unique(x.p.cell_index[r>0.])) for r in subset],
                         "phase_h":[m2.hours(v) for v in unit], "r":abs(unit).tolist(),
                         "paired":paired_half(x,d,keep), "rotation_h":m2.hours(unit[2]*unit[0].conj()),
                         "change_pa":mean[2]-mean[0]}
        share = w @ hit
        plus, minus = [np.array(rec[k]["means_pa"]) for k in HALVES]
        balanced = .5*(plus+minus)
        unit_eq = .5*(vectors[1]+vectors[2])
        rec["equal_mix_phase"] = {"phase_h":[m2.hours(v) for v in unit_eq],
                                 "r":abs(unit_eq).tolist(),
                                 "rotation_h":m2.hours(unit_eq[2]*unit_eq[0].conj())}
        mix, within = partition(share, plus, minus)
        if abs(mix+within-rec["all"]["change_pa"]) > 1.e-7:
            raise ValueError("failed decomposition")
        stats.append((balanced, mix, within))
        rec.update({"reinforcing_share":share.tolist(), "equal_mix_pa":balanced.tolist(),
                    "mix_pa":mix, "within_pa":within})
        # A year draw can lose a whole half. Do not impute a missing mean.
        total, frac, first = years[:,:,d].transpose(2,0,1)
        for name, num, den in (("reinforcing",first,frac), ("opposing",total-first,1.-frac)):
            valid = (den[:,[0,2]] > 1.e-10).all(axis=1)
            average = num[valid][:,[0,2]]/den[valid][:,[0,2]]
            rec[name]["valid_draws"] = int(valid.sum())
            rec[name]["year_95_pa"] = state.cycle.ranges(average[:,1]-average[:,0])
        # Paired contrasts require both halves in both endpoint eras.
        ok = ((frac>1.e-10)&(frac<1.-1.e-10))[:,[0,2]].all(axis=1)
        part = frac[ok][:,[0,2]]
        up = first[ok][:,[0,2]]/part
        down = (total-first)[ok][:,[0,2]]/(1.-part)
        both, pos = vectors_year[ok][:,[0,2],d].transpose(2,0,1)
        u = .5*(pos/part+(both-pos)/(1.-part))
        difference = u[:,1]*u[:,0].conj()*unit_eq[0]*unit_eq[2].conj()
        rec["equal_mix_phase"]["rotation_error_95_h"] = (
            np.percentile(abs(np.angle(difference)),95)*m2.PERIOD/(2*np.pi))
        rec["both_halves_draws"] = int(ok.sum())
        rec["reinforcing_minus_opposing_change_pa"] = (plus[2]-plus[0])-(minus[2]-minus[0])
        rec["difference_year_95_pa"] = state.cycle.ranges((up-down)[:,1]-(up-down)[:,0])
        n = state.group_means(x.p,hit.astype(float))[:,d::2]
        rec["cells_with_both_halves_at_endpoints"] = int(((n>0.)&(n<1.))[:,[0,2]].all(axis=1).sum())
        out[label] = rec
    eq, mix, within = [a-b for a,b in zip(stats[1],stats[0],strict=True)]
    # Equalize the two halves within every depth by era, not within sparse cells.
    total, frac, first = years[:,[0,2]].transpose(3,0,1,2)
    valid = ((frac>1.e-10)&(frac<1.-1.e-10)).all(axis=(1,2))
    equal = .5*(first[valid]/frac[valid]+(total[valid]-first[valid])/(1.-frac[valid]))
    change = lambda a: (a[:,1,1]-a[:,1,0])-(a[:,0,1]-a[:,0,0])
    out["gap"] = {"equal_mix_pa":eq.tolist(), "equal_mix_change_pa":eq[2]-eq[0],
                  "equal_mix_year_95_pa":state.cycle.ranges(change(equal)),
                  "valid_draws":int(valid.sum()), "year_95_pa":state.cycle.ranges(change(total)),
                  "mix_pa":mix, "within_pa":within}
    # A second diagnostic keeps the exact receiver mix by only changing its controls.
    same = positive == hit[:,None]
    reference = (same*x.z[:,:,0].real).sum(axis=1)/same.sum(axis=1)
    gap = state.gap_by_cell(x.p, z-reference)
    deep = state.group_means(x.p,z-reference)[:,1::2]
    out["matched_half"] = {**state.weighted(x.p, gap),
                           "min_times":int(same.sum(axis=1).min()),
                           "max_times":int(same.sum(axis=1).max()),
                           "deep_cells":m2.count_changes(deep), "gap_cells":m2.count_changes(gap),
                           "deep_by_cell_pa":deep.tolist(), "gap_by_cell_pa":gap.tolist(),
                           "deep_pa":(x.w[:,1] @ (z-reference)).tolist()}
    return out


def factorial(y):
    """Inclusion-exclusion on axis zero. Bit j indicates the jth tide."""
    n = len(y)
    if n < 2 or n & (n-1):
        raise ValueError("all subsets required")
    effect = np.array(y, copy=True)
    for bit in range(n.bit_length()-1):
        step = 1 << bit
        for start in range(0,n,2*step):
            effect[start+step:start+2*step] -= effect[start:start+step]
    if not np.allclose(effect.sum(axis=0), y[-1], atol=1.e-9, rtol=1.e-11):
        raise ValueError("factorial sum does not close")
    return effect


def load_rates(x):
    src = json.loads(SIM.read_text())
    old = json.loads(hydro.SIM.read_text())
    if (src["input_sha256"] != state.sha(hydro.INPUT) or old["input_sha256"] != src["input_sha256"]
            or src["mask_bits"] != list(WAVES)):
        raise ValueError("changed history source")
    for t, a, b in zip(x.times, src["targets"], old["targets"], strict=True):
        if abs(t-a["time"]) > 1.e-8 or abs(t-b["time"]) > 1.e-8:
            raise ValueError("changed event ordering")
        for j, key in ((0,"without"), (15,"with")):
            if not np.allclose(a["logs"][j], b["cases"]["full"][key], atol=1.e-10, rtol=0.):
                raise ValueError("failed single history replay")
    rates = np.array([r["logs"] for r in src["targets"]]).transpose(1,0,2)
    if rates.shape != (16, *x.z.shape[:2]) or not np.isfinite(rates).all():
        raise ValueError("missing component")
    return rates


def summarize(x, logp):
    stress = hydro.expectation(x, logp)
    deep = hydro.deep_by_cell(x, stress)
    gaps = state.gap_by_cell(x.p, stress[:,0].real)
    total = state.gap_by_cell(x.p, stress.sum(axis=1).real)
    phase = hydro.phase_summary_for_rates(x, logp)["M2"]["deep"]
    actual = state.gap_by_cell(x.p, x.z[:,0,0].real)
    return {"m2":state.weighted(x.p,gaps), "total":state.weighted(x.p,total),
            "deep_m2_pa":(x.p.weight @ deep).tolist(), "deep_m2_phase":phase,
            "deep":hydro.deep_comparison(x, stress), "gap_switches":hydro.models.switches(actual,gaps),
            "cell_gaps_pa":gaps.tolist(), "cell_deep_pa":deep.tolist()}


def physics(x):
    rates = load_rates(x)
    log_effect = factorial(rates)
    # Form time probabilities separately in every physical experiment.
    logps = np.array([state.log_weights(v) for v in rates])
    mean = np.array([hydro.expectation(x, a).real for a in logps])
    stress_effect = factorial(mean)
    terms = {}
    for j, (y, log) in enumerate(zip(stress_effect,log_effect,strict=True)):
        label = " ".join(t for i,t in enumerate(WAVES) if (j >> i)&1) or "no ocean"
        centered = log-log.mean(axis=1,keepdims=True)
        m2_gap = state.gap_by_cell(x.p, y[:,0])
        all_gap = state.gap_by_cell(x.p, y.sum(axis=1))
        terms[label] = {"m2_pa":x.p.weight @ state.change(m2_gap),
                        "total_pa":x.p.weight @ state.change(all_gap),
                        "max_abs_centered_log":abs(centered).max(),
                        "rms_centered_log":np.sqrt(np.mean(centered**2))}
    with_ms = [i for i in range(16) if i & 3 == 3]
    reconstructions = {
        "full":rates[-1], "separate":log_effect[[0,1,2,4,8]].sum(axis=0),
        "no_pair":rates[-1]-log_effect[3],
        "no_joint_ms":rates[-1]-log_effect[with_ms].sum(axis=0)}
    results = {}
    full = mean[-1]
    for label, v in reconstructions.items():
        lp = state.log_weights(v)
        y = full-hydro.expectation(x,lp).real
        delta = state.gap_by_cell(x.p,y[:,0])
        results[label] = {**summarize(x,lp),
                          "full_minus_m2_pa":x.p.weight @ state.change(delta),
                          "full_minus_total_pa":x.p.weight @ state.change(state.gap_by_cell(x.p,y.sum(axis=1))),
                          "max_event_difference_m2_pa":abs(y[:,0]).max(),
                          "full_minus_log":state.timing_log(x.p,logps[-1,:,0]-lp[:,0])}
    return {"cases":results, "factorial":terms}


def run():
    if __package__:
        from . import loading_beats_models as models
    else:
        import loading_beats_models as models
    x = hydro.read_inputs()
    raw, sky = clocks(x)
    alignment, modulation = interference(raw[:,:,0],raw[:,:,1])
    local = split(x,alignment)
    astro = split(x,interference(sky[:,:,0],sky[:,:,1])[0])
    prev = json.loads(PREVIOUS.read_text())
    observed = summarize_observed(x)
    actual = observed["m2"]["change_pa"]
    if (abs(actual-prev["observed"]["M2"]["change_pa"])>1.e-7 or
            not np.allclose(local["gap"]["year_95_pa"],prev["frequencies"][0]["year_95_pa"],
                            atol=1.e-7,rtol=0.)):
        raise ValueError("changed previous gap")
    physical = physics(x)
    full = physical["cases"]["full"]["m2"]["change_pa"]
    if abs(full-prev["time_domain"]["full"]["with"]["M2"]["change_pa"]) > 1.e-7:
        raise ValueError("hydraulic gap changed")
    fits = models.evaluate(x,modulation,summarize)
    rows = [("At event times",actual), ("Hydraulic model",full)]
    for mode, title in (("steady","Steady"),("by_era","By era,")):
        for key, subtitle in (("main","main tides"),("interactions","with interactions")):
            rows.append((title+" "+subtitle,fits[mode]["models"][key]["m2"]["change_pa"]))
    cells = []
    for j,c in enumerate(prev["cells"]):
        if not np.allclose(c["observed_pa"][0],observed["cell_gaps_pa"][j],atol=1.e-7,rtol=0.):
            raise ValueError("changed cell")
        deep = (x.p.cell_index==j)&x.mask
        counts = np.bincount(x.p.group[deep&(alignment[:,0].real>=0.)]//2,minlength=3)
        cells.append({"center":c["center"],"counts":c["counts"],"weight":c["weight"],
                      "deep_reinforcing_counts":counts.tolist()})
    return {"plan_sha256":state.sha(PLAN), "hydraulics_sha256":state.sha(PREVIOUS),
            "events":len(raw), "eras":prev["eras"], "cells":cells,
            "year_95_pa":local["gap"]["year_95_pa"], "observed":observed,
            "period_days":360./(30.-m2.SPEED)/24.,
            "modulation_percentiles":np.percentile(modulation[:,0],[0,25,50,75,100]).tolist(),
            "split":local, "astronomical":astro, "physics":physical,
            "fits":fits,"chart":[{"label":k,"change_pa":v} for k,v in rows]}


def summarize_observed(x):
    obs = x.z[:,0].real
    return {"m2":state.weighted(x.p,state.gap_by_cell(x.p,obs[:,0])),
            "total":state.weighted(x.p,state.gap_by_cell(x.p,obs.sum(axis=1))),
            "cell_gaps_pa":state.gap_by_cell(x.p,obs[:,0]).tolist(),
            "cell_deep_pa":hydro.deep_by_cell(x,obs).tolist()}


if __name__ == "__main__":
    print(json.dumps(run(), indent=2, sort_keys=True, allow_nan=False))
