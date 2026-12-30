"""Attach slab sections to the fixed panel, then score paired rate histories."""
import argparse
from collections import Counter
import json
import math

import numpy as np

if __package__:
    from . import loading_slab_temperature as mesh, loading_state as state
else:
    import loading_slab_temperature as mesh, loading_state as state

CACHE = state.CACHE / "thermal-slab"
PLAN = state.STUDY / "petrology-plan.md"
LEDGER = state.STUDY / "slab-temperature.json"


def profile(event, frame):
    depth = event["depth"]
    if depth <= 40:
        return {"status": "shallow_control"}
    if not 70 < depth <= 150:
        raise ValueError("unexpected depth group")
    if not frame or frame["overlap"]:
        return {"status": "missing_or_overlapping_slab"}
    inward = frame["inward_km"]
    if not 7 <= inward <= 50:
        return {"status": "outside_mantle_band"}
    center = [math.floor(event[key] + .5) for key in ("lat", "lon")]
    name = mesh.segment_for(frame["id"], center)
    if name is None:
        return {"status": "no_regional_section"}

    def sample(z):
        pair = [mesh.temperature(name, z, inward, mode) for mode in ("steady", "transient")]
        return None if None in pair else [z, *pair]

    point = sample(depth)
    if point is None:
        return {"status": "outside_mesh"}
    # Midpoint quadrature along the same normal offset, 20 kyr per step.
    speed = mesh.parameters(name)["descent_km_myr"]
    history = [sample(depth - speed*(i+.5)*.02) for i in reversed(range(10))]
    # Independent resolution check on the primary geotherm only.
    refined = []
    for i in reversed(range(100)):
        z = depth - speed*(i+.5)*.002
        t = mesh.temperature(name, z, inward)
        refined.append(None if t is None else [z, t])
    return {"status": "mantle", "section": name, "inward_km": inward,
            "point": point, "burial": history, "refined": refined}


def prepare():
    path = state.CACHE / "state-input.json"
    sites = json.loads((CACHE / "sites.json").read_text())
    if sites["state_sha256"] != state.sha(path):
        raise ValueError("Slab2 frames from another panel")
    return {"state_sha256": state.sha(path), "plan_sha256": state.sha(PLAN),
            "ledger_sha256": state.sha(LEDGER),
            "profiles": [profile(q, frame) for q, frame in
                         zip(json.loads(path.read_text())["targets"], sites["frames"], strict=True)]}


def histories():
    src = CACHE / "input.json"
    request = json.loads(src.read_text())
    run = json.loads((CACHE / "simulation.json").read_text())
    if (run["input_sha256"] != state.sha(src) or request["plan_sha256"] != state.sha(PLAN)
            or request["ledger_sha256"] != state.sha(LEDGER)
            or request["state_sha256"] != state.sha(state.CACHE / "state-input.json")):
        raise ValueError("simulation, panel, geotherms or plan changed")
    profiles, rows = request["profiles"], run["targets"]
    original = json.loads((state.CACHE / "state-input.json").read_text())["targets"]
    for ref, q, r in zip(original, profiles, rows, strict=True):
        if (q["status"] == "mantle") != (r is not None):
            raise ValueError("changed mantle support")
        if r and abs(r["time"]-ref["time"]) > 1e-8:
            raise ValueError("changed thermal receiver")
    return profiles, rows


def combine(base, results, case):
    """Keep the original matched receiver pair wherever the band is unsupported."""
    pair = [v.copy() for v in base]
    if len(results) != len(pair[0]):
        raise ValueError("changed sample")
    for i, row in enumerate(results):
        if row is None:
            continue
        record = row["cases"][case]
        if "stop" in record:
            return None
        for target, key in zip(pair, ("with", "without")):
            data = np.asarray(record[key])
            if data.shape != target[i].shape or not np.isfinite(data).all():
                raise ValueError("invalid rate history")
            target[i] = data
    return pair


def distribution(v):
    return np.percentile(v, [0, 50, 100]).tolist()


def summarize(records):
    wet = [r["diagnostics"] for r in records if "stop" not in r]
    dry = [r["dry_diagnostics"] for r in records if "stop" not in r]
    stops = [r for r in records if "stop" in r]
    info = {"completed": len(wet), "stops": dict(Counter(r["stop"] for r in stops)),
            "gain_above_one_including_stops": sum(r["diagnostics"]["peak_gain"] > 1 for r in records)}
    if stops:
        info["stopped_peak_rise_k"] = distribution([r["diagnostics"]["peak_rise_k"] for r in stops])
    if not wet:
        return info
    info["min_compression_pa"] = min(r["min_pa"] for r in records if "stop" not in r)
    info["min_median_max"] = {key: distribution([q[key] for q in wet])
                              for key in wet[0] if not isinstance(wet[0][key], bool)}
    jan = [r["january"] for r in records if "stop" not in r]
    info["gain_above_one_without_ocean"] = sum(q["peak_gain"] > 1 for q in dry)
    info["above_one_during_target_year"] = sum(q["above_days"] > j["above_days"]
                                              for q, j in zip(wet, jan))
    info["rise_over_50k"] = sum(q["peak_rise_k"] >= 50 for q in wet)
    info["rise_over_50k_before_year"] = sum(q["peak_rise_k"] >= 50 for q in jan)
    info["rise_over_50k_without_ocean"] = sum(q["peak_rise_k"] >= 50 for q in dry)
    hot = [q for q in wet if q["margin_k"] > 0]
    info["initially_hot"] = len(hot)
    info["initially_hot_below_one_percent_of_starting_stock"] = sum(
        q["stock_fraction"] < .0005 for q in hot)
    info["nearest_initial_boundary_k"] = min(abs(q["margin_k"]) for q in wet)
    info["change_in_50k_class_with_ocean"] = sum((a["peak_rise_k"] >= 50) != (b["peak_rise_k"] >= 50)
                                                for a, b in zip(wet, dry))
    info["near_20k"] = sum(abs(q["margin_k"]) <= 20 for q in wet)
    info["phase_crossings"] = sum(q["crossing"] for q in wet)
    info["pure"] = sum(q["pure"] for q in wet)
    info["water_above_0_001_mg_kg"] = sum(q["water_mg_kg"] > .001 for q in wet)
    info["max_abs_ocean_effect"] = {
        key: max(abs(a[key]-b[key]) for a, b in zip(wet, dry))
        for key in ("water_mg_kg", "peak_pore_pa", "relief_pa", "peak_rise_k")}
    return info


def geography(p):
    # Only the full replay needs the transfer study's finite-source library.
    if __package__:
        from . import loading_reconstruction as reconstruction
    else:
        import loading_reconstruction as reconstruction
    sites = reconstruction.centers(p.cells)
    return sites, reconstruction.regions(sites)


def supported(d, panel, active):
    keep = np.zeros(len(d.year), dtype=bool)
    keep[panel.index] = (d.side[panel.index] == 0) | active
    p = state.cycle.Panel(d, keep, d.era, 3, resample=False)
    if not p.size:
        return None
    _, p.clusters = geography(p)
    p.draws = state.cycle.bootstrap(p.clusters, p.weight)
    return p


def score(p, d, cases):
    actual = state.gap_by_cell(p, d.track[p.index, 0])
    prior = cases["prior"]
    baseline = state.gap_by_cell(p, prior["with"])
    obs, ref = state.change(actual), state.change(baseline)
    reverse = (actual[:, 0] > 0) & (actual[:, -1] < 0)
    out = {"counts": p.counts.sum(axis=0).tolist(), "regions": len(set(p.clusters)),
           "centers": geography(p)[0], "events": len(p.index),
           "observed": state.weighted(p, actual), "positive_to_negative": int(reverse.sum())}
    early = (actual[:, 0] > 0) & (actual[:, 1] < 0)
    out["first_switches"] = int(early.sum())
    comparison = {}
    for name, r in cases.items():
        prediction = state.gap_by_cell(p, r["with"])
        val = state.weighted(p, prediction)
        val["ocean_increment"] = state.weighted(p, state.gap_by_cell(p, r["tidal"]))
        val["vs_prior"] = state.error(p, obs, state.change(prediction), ref)
        val["log_vs_prior"] = state.timing_log(p, r["log_uniform"]-prior["log_uniform"])
        val["matched_reversals"] = int(np.sum(reverse & (prediction[:, 0] > 1e-9)
                                               & (prediction[:, -1] < -1e-9)))
        val["matched_first_switches"] = int(np.sum(early & (prediction[:, 0] > 1e-9)
                                                   & (prediction[:, 1] < -1e-9)))
        val["max_receiver_difference_pa"] = abs(r["with"]-prior["with"]).max()
        if name in ("prior", "full"):
            val["vs_uniform"] = state.error(p, obs, state.change(prediction), np.zeros(p.size))
            val["log_vs_no_ocean"] = state.timing_log(p, r["log_tidal"])
            val["without_ocean"] = state.weighted(p, state.gap_by_cell(p, r["without"]))
            val["positive_to_negative"] = int(np.sum((prediction[:, 0] > 1e-9)
                                                       & (prediction[:, -1] < -1e-9)))
        comparison[name] = val
    out["cases"] = comparison
    out["observed_year_check"] = p.years(d, d.y)
    if "full" in cases:
        residual = d.y.copy()
        residual[p.index] -= cases["full"]["with"]
        out["residual_year_check"] = p.years(d, residual)
        out["phase_check"] = state.simulated(p, d.track[p.index], cases["full"]["probability"],
                                             out["observed"]["change_pa"], comparison["full"]["change_pa"])
    return out


def sampling(profiles):
    """Advect material 40 years down the fixed section to gauge the time scale."""
    delta = []
    for q in profiles:
        if q["status"] == "mantle":
            z, t, _ = q["point"]
            name = q["section"]
            dz = mesh.parameters(name)["descent_km_myr"] * 40.e-6
            after = mesh.temperature(name, z+dz, q["inward_km"])
            if after is not None:
                delta.append(after-t)
    return {"count": len(delta), "min_median_max_abs_k": distribution(np.abs(delta))}


def cells(p, d, cases, profiles, results):
    obs = state.gap_by_cell(p, d.y[p.index])
    model = {k: state.gap_by_cell(p, r["with"]) for k, r in cases.items() if k in ("prior", "full", "fine", "warm_fine")}
    rows = []
    for i, center in enumerate(geography(p)[0]):
        ids = np.flatnonzero(p.cell_index == i)
        ids = [j for j in ids if results[j] is not None]
        row = {"center": center, "weight": p.weight[i], "counts": p.counts[i].tolist(),
               "observed_pa": obs[i].tolist(), "sections": sorted({profiles[j]["section"] for j in ids}),
               **{key+"_pa": g[i].tolist() for key, g in model.items()}}
        by_era = [[results[j]["cases"]["full"]["diagnostics"] for j in ids
                   if p.group[j] == 2*era+1] for era in range(3)]
        row["mantle_counts"] = [len(v) for v in by_era]
        for key in ("temperature_c", "margin_k", "water_mg_kg", "peak_gain"):
            row["mean_"+key] = [np.mean([q[key] for q in v]) if v else None for v in by_era]
        rows.append(row)
    return rows


def run():
    profiles, results = histories()
    rows, d, p = state.inputs.panel()
    rates, _, discrepancy = state.checked_rates(rows, d, p)
    track = d.track[p.index]
    active = np.array([r is not None for r in results])
    prior = state.response(track, *rates["full"])
    cases = {"prior": prior}
    diagnostics = {}
    for case in next(r for r in results if r)["cases"]:
        diagnostics[case] = summarize([r["cases"][case] for r in results if r])
        matched = rates["half_hour" if case.endswith("half_hour") else "full"]
        pair = combine(matched, results, case)
        if pair is not None:
            cases[case] = state.response(track, *pair)
    main = score(p, d, cases)
    for name, r in cases.items():
        if name != "prior":
            same_step = state.response(track, *rates["half_hour"]) if name.endswith("half_hour") else prior
            diff = state.gap_by_cell(p, r["tidal"]-same_step["tidal"])
            main["cases"][name]["added_ocean_effect_pa"] = (p.weight @ diff).tolist()
    old = state.STUDY / "state-results.json"
    previous = json.loads(old.read_text())
    for a, b in ((main["observed"], previous["observed"]),
                 (main["cases"]["prior"], previous["cases"]["full"])):
        if not np.allclose(a["gaps_pa"], b["gaps_pa"], rtol=0, atol=1e-7):
            raise ValueError("failed to replay earlier comparison")
    checks = {"max_track_error_pa": discrepancy}
    if "full" in cases and "half_hour" in cases:
        checks["max_timestep_error_pa"] = abs(cases["full"]["with"]-cases["half_hour"]["with"]).max()
        fine_control = state.response(track, *rates["half_hour"])
        changes = {}
        for k, base in (("full", prior), ("half_hour", fine_control)):
            diff = cases[k]["with"]-base["with"]
            changes[k] = p.weight @ state.change(state.gap_by_cell(p, diff))
        checks["matched_increment_pa"] = changes
    for primary, sensitivity in (("full", "refined_burial"), ("warm_fine", "warm_fine_half_hour")):
        if primary in cases and sensitivity in cases:
            diff = cases[sensitivity]["with"]-cases[primary]["with"]
            checks[sensitivity] = {"change_difference_pa": p.weight @ state.change(state.gap_by_cell(p, diff)),
                                   "max_receiver_difference_pa": abs(diff).max()}
    sub = supported(d, p, active)
    restricted = None
    if sub is not None:
        ids = np.searchsorted(p.index, sub.index)
        assert np.array_equal(p.index[ids], sub.index)
        filtered = {k: {field: x[ids] for field, x in r.items()}
                    for k, r in cases.items() if k in ("full", "prior")}
        restricted = score(sub, d, filtered)
    return {"prior_sha256": state.sha(old), "plan_sha256": state.sha(PLAN),
            "ledger_sha256": state.sha(LEDGER), "eras": previous["eras"],
            "coverage": dict(Counter(q["status"] for q in profiles)),
            "background_40yr": sampling(profiles), "all": main,
            "supported": restricted, "diagnostics": diagnostics,
            "cells": cells(p, d, cases, profiles, results), "checks": checks}


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--prepare", action="store_true")
    args = parser.parse_args()
    data = prepare() if args.prepare else run()
    print(json.dumps(data, indent=2 if not args.prepare else None, allow_nan=False, sort_keys=True))
