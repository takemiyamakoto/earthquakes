"""Compare conditional timing under fixed and evolving fault response.

Rates and the individual earthquake histories stay in the ignored cache.
The published output contains only aggregate comparisons and diagnostics.
"""
import hashlib
import json

import numpy as np

if __package__:
    from . import loading_state_input as inputs, loading_cycle as cycle
else:
    import loading_state_input as inputs, loading_cycle as cycle

STUDY = cycle.STUDY
CACHE = cycle.ROOT / ".cache/loading"
N = 127
DRAWS = 9999


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def log_weights(log_rate):
    """One probability distribution per receiver and calendar year."""
    v = log_rate - np.max(log_rate, axis=1, keepdims=True)
    return v - np.log(np.exp(v).sum(axis=1, keepdims=True))


def response(track, wet, dry):
    """All event-level Pa values are relative to the uniform control mean."""
    wa, wb = log_weights(wet), log_weights(dry)
    expected = (np.exp(wa)*track).sum(axis=1)
    secular = (np.exp(wb)*track).sum(axis=1)
    # A uniform distribution on a centered track has exactly zero excess.
    # Eliminate floating-point signs before counting any reversals.
    expected[np.ptp(wet, axis=1) == 0.] = 0.
    secular[np.ptp(dry, axis=1) == 0.] = 0.
    return {"with": expected, "without": secular, "tidal": expected-secular,
            "log_uniform": wa[:, 0]+np.log(N), "log_tidal": wa[:, 0]-wb[:, 0],
            "probability": np.exp(wa)}


def group_means(p, x):
    """Retain the original membership for all six depth-by-era groups."""
    if len(x) != len(p.index):
        raise ValueError("target count changed")
    return np.bincount(p.code, weights=x, minlength=p.size*6).reshape(p.size, 6)/p.counts


def gap_by_cell(p, x):
    m = group_means(p, x)
    return m[:, 1::2]-m[:, ::2]


def change(gaps):
    return gaps[:, -1]-gaps[:, 0]


def weighted(p, x):
    mean = p.weight @ x
    return {"gaps_pa": mean.tolist(), "change_pa": mean[-1]-mean[0],
            "adjacent_pa": np.diff(mean).tolist(),
            "spatial_95": cycle.ranges(p.draws @ change(x))}


def timing_log(p, x):
    # Report the ordinary mean across events as well as a mean balancing
    # the six groups in each cell. Positive favors the numerator.
    balanced = group_means(p, x).mean(axis=1)
    return {"mean_nats_event": x.mean(), "balanced_nats": p.weight @ balanced,
            "balanced_spatial_95": cycle.ranges(p.draws @ balanced)}


def error(p, obs, fit, compare):
    a, b = (obs-fit)**2, (obs-compare)**2
    rmse = np.sqrt(p.weight @ a)
    return {"rmse_pa": rmse, "delta_rmse_pa": rmse-np.sqrt(p.weight @ b),
            "paired_spatial_95": cycle.ranges(np.sqrt(p.draws @ a)-np.sqrt(p.draws @ b))}


def simulated(p, track, weights, actual, center):
    """Conditional range assuming independent phase draws at fixed receivers."""
    rng = np.random.default_rng(19491)
    contrast = p.weight[p.cell_index]*p.sign[p.group]/p.counts.ravel()[p.code]
    values = np.zeros(DRAWS)
    for w, y, a in zip(weights,track,contrast):
        if a == 0.:
            continue
        cumulative = np.cumsum(w)
        cumulative[-1] = 1.
        values += a*y[np.searchsorted(cumulative, rng.random(DRAWS))]
    tail = (1+int((np.abs(values-center) >= abs(actual-center)).sum()))/(DRAWS+1)
    return {"draws": DRAWS, "conditional_95_pa": cycle.ranges(values),
            "two_sided_about_model": tail}


def diagnose(p, actual, r, full):
    fit, dry, tide = [gap_by_cell(p,r[k]) for k in ("with", "without", "tidal")]
    effect = change(fit)
    obs = change(actual)
    total = weighted(p,fit)
    total.update({"mean_excess_pa": (p.weight @ group_means(p,r["with"])).tolist(),
                  "no_ocean": weighted(p,dry), "ocean_increment": weighted(p,tide),
                  "vs_uniform": error(p,obs,effect,np.zeros(p.size)),
                  "vs_no_ocean": error(p,obs,effect,change(dry)),
                  "log_vs_uniform": timing_log(p,r["log_uniform"]),
                  "log_vs_no_ocean": timing_log(p,r["log_tidal"]),
                  "residual_pa": p.weight @ (obs-effect),
                  "full_minus_case_pa": p.weight @ (full-effect),
                  "positive_to_negative": int(((fit[:,0]>1e-9) & (fit[:,-1] < -1e-9)).sum()),
                  "negative_tidal_increments": int((r["tidal"] < -1e-9).sum())})
    return total


def checked_rates(rows, d, p):
    path = CACHE/"state-input.json"
    request = json.loads(path.read_text())
    result = json.loads((CACHE/"state-simulation.json").read_text())
    plan = sha(STUDY/"state-plan.md")
    if (request["plan_sha256"] != plan or result["plan_sha256"] != plan
            or result["input_sha256"] != sha(path)):
        raise ValueError("input or plan changed")
    out = result["targets"]
    for i, req, v in zip(p.index, request["targets"], out, strict=True):
        if (not np.isclose(req["time"],v["time"],rtol=0.,atol=1e-8)
                or any(abs(req[k]-rows[i][k])>1e-8 for k in ("lat","lon","depth","mw","year"))):
            raise ValueError("reordered targets")
    x = np.array([r["ocean_pa"] for r in out])
    track = d.track[p.index]
    discrepancy = np.max(np.abs(track-(x-x.mean(axis=1,keepdims=True))))
    if not np.isfinite(discrepancy) or discrepancy > 1e-5:
        raise ValueError("new tidal synthesis disagrees with historical comparison")
    rates, state = {}, {}
    for k in out[0]["cases"]:
        a, b = [np.array([r["cases"][k][field] for r in out]) for field in ("with","without")]
        if (a.shape != track.shape or b.shape != track.shape or not np.isfinite([a,b]).all()):
            raise ValueError("invalid rate series")
        rates[k] = a, b
        jan = np.array([r["cases"][k]["january"] for r in out])
        state[k] = {"min_compression_pa": min(r["cases"][k]["min_pa"] for r in out),
                    "jan_p05_median_p95": np.percentile(jan,[5,50,95],axis=0).T.tolist()}
    return rates, state, discrepancy


def comparisons(rates, track, deep):
    cases = {k: response(track,*pair) for k,pair in rates.items()}
    # Change only the assigned compression in one depth group.
    for label, high in (("stronger_deep",deep), ("stronger_shallow", ~deep)):
        combined = [np.where(high[:,None],x,y) for x,y in zip(rates["high_compression"], rates["full"])]
        cases[label] = response(track,*combined)
    zero = np.zeros_like(track)
    for label, scale in [("uniform", None), ("instant", 100000.), ("instant_extreme", 2000.)]:
        cases[label] = response(track,zero if scale is None else track/scale,zero)
    return cases


def run():
    rows,d,p = inputs.panel()
    track = d.track[p.index]
    actual = gap_by_cell(p,track[:,0])
    rates, state, discrepancy = checked_rates(rows,d,p)
    cases = comparisons(rates,track,d.side[p.index] == 1)
    full, fine = cases["full"], cases["half_hour"]
    model = gap_by_cell(p,full["with"])
    ref = inputs.reference()
    result = {"plan_sha256":sha(STUDY/"state-plan.md"),
              "prior_sha256":sha(STUDY/"transfer-results.json"),
              "eras":ref["eras"],"events":len(p.index),"counts":p.counts.sum(axis=0).tolist(),
              "regions":len(set(p.clusters)),"observed":weighted(p,actual),
              "mean_observed_excess_pa": (p.weight @ group_means(p,d.y[p.index])).tolist(),
              "state":state,"state_fields":["pressure_pa","creep_relief_pa","normalized_age","log_rate"],
              "cases":{}, "cells":[],
              "checks":{"track_max_abs_pa":discrepancy,
                        "step_max_receiver_excess_pa":abs(full["with"]-fine["with"]).max(),
                        "step_max_lograte":abs(rates["full"][0]-rates["half_hour"][0]).max(),
                        "step_change_pa":p.weight @ change(gap_by_cell(p,full["with"]-fine["with"]))}}
    if not np.isclose(result["observed"]["change_pa"],ref["stress"]["observed"],atol=1e-7,rtol=0.):
        raise ValueError("observed change failed to replay")
    for k,r in cases.items():
        info = diagnose(p,actual,r,change(model))
        if k in ("full","uniform","instant"):
            info["phase_check"] = simulated(p,track,r["probability"],
                                             result["observed"]["change_pa"],info["change_pa"])
        result["cases"][k] = info
    result["cases"]["full"]["vs_instant"] = error(
        p, change(actual),change(model),change(gap_by_cell(p,cases["instant"]["with"])))
    # First-order high-frequency limit for a positive exponential gain.
    # A diagnostic of the role of the tide amplitude at these receivers.
    linear = track.var(axis=1)/100000.
    result["small_load_check"] = {
        "by_group_pa": (p.weight @ group_means(p,linear)).tolist(),
        "rms_load_pa": np.sqrt(100000.*(p.weight @ group_means(p,linear))).tolist(),
        "gaps": weighted(p,gap_by_cell(p,linear)),
        "max_instant_difference_pa": float(abs(cases["instant"]["with"]-linear).max())}
    residual = d.y.copy()
    residual[p.index] -= full["with"]
    result["residual_year_check"] = p.years(d,residual)
    sec = gap_by_cell(p,full["without"])
    direct = gap_by_cell(p,cases["instant"]["with"])
    for j,c in enumerate(ref["cells"]):
        result["cells"].append({"center":c["center"],"weight":p.weight[j],"counts":c["counts"],
                                "actual_pa":actual[j].tolist(),"full_pa":model[j].tolist(),
                                "no_ocean_pa":sec[j].tolist(),"instant_pa":direct[j].tolist(),
                                "ocean_increment_pa":(model[j]-sec[j]).tolist(),
                                "residual_change_pa":change(actual-model)[j]})
    return result


if __name__ == "__main__":
    print(json.dumps(run(), indent=2, allow_nan=False, sort_keys=True))
