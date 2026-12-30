"""Explore the previous ocean timing reversal using histories of deformation."""
import hashlib
import json

import numpy as np

if __package__:
    from . import loading_campaign as campaign, loading_cycle as cycle, loading_geodesy as geo
    from . import loading_gps as gps, loading_transfer as tr, loading_rupture as rupture
else:
    import loading_campaign as campaign, loading_cycle as cycle, loading_geodesy as geo
    import loading_gps as gps, loading_transfer as tr, loading_rupture as rupture

STUDY = tr.STUDY
YEARS = np.arange(1986, 2026)


def read(name):
    return json.loads((STUDY/name).read_text())


def centers(cells):
    return [(int(c//360-90), int((c%360+180)%360-180)) for c in cells]


def regions(sites):
    """Transitive clusters, so nearby histories stay in the same draw."""
    group = np.arange(len(sites))
    for i, a in enumerate(sites):
        for j, b in enumerate(sites[:i]):
            if gps.distance(a, b) <= 700:
                group[group == group[i]] = group[j]
    return group


def original(d):
    panel = geo.fixed_map(d)
    last = read("geodesy-results.json")
    omit = {r["cell"] for r in last["500"]["later"]["selected"]}
    target = [r for r in last["cells"] if r["id"] not in omit]
    if len(target) != 11 or centers(panel.cells) != [tuple(c["center"]) for c in last["cells"]]:
        raise ValueError("changed geography")
    p = subset(d, panel.cells[[c["id"] for c in target]])
    weight = np.array([c["weight"] for c in target])
    old = last["support_audit"]["without_later_pair"]
    if not (np.allclose(weight/weight.sum(), p.weight)
            and np.array_equal([c["events"] for c in target], p.counts)
            and np.allclose(p.describe(d.y)["gaps"], old["gaps_pa"], atol=1e-7, rtol=0)):
        raise ValueError("previous comparison failed to replay")
    return p, float(weight.sum())


def subset(d, cells):
    p = cycle.Panel(d, d.valid & np.isin(d.cell, cells), d.era, 3)
    p.clusters = regions(centers(p.cells))
    p.draws = cycle.bootstrap(p.clusters, p.weight)
    return p


def estimates(rows, d, p, cat):
    ids = np.flatnonzero(d.valid)
    targets = np.array([cat.match(rows[i]) for i in ids])
    if len(set(targets)) != len(ids):
        raise ValueError("reused target mechanism")
    values = np.full((len(rows), len(tr.VARIANTS)), np.nan)
    shear = np.zeros(len(rows))
    counts = np.zeros((len(rows), 3), dtype=int)
    series = np.zeros((len(rows), len(YEARS)))
    fixed = set(p.index)
    for i, target in zip(ids, targets):
        values[i], shear[i], counts[i], history = cat.history(target, i in fixed)
        if i in fixed:
            series[i] = history
    if not np.allclose(series[p.index, d.year[p.index]-1986], values[p.index, 0]):
        raise ValueError("fixed-receiver trajectory diverges at event year")
    stress = dict(zip(tr.VARIANTS, values.T))
    finite = rupture.finite_history(cat, targets)
    for name, x in zip(("shallow_plane", "steep_plane", "finite_far", "finite"),
                       (*finite.T, finite[:, :2].mean(axis=1))):
        stress[name] = np.full(len(rows), np.nan)
        stress[name][ids] = x
    return stress, shear, counts, series


def training(d, p, buffer):
    ids, inverse = np.unique(d.cell, return_inverse=True)
    up = tr.frame(*np.array(centers(ids)).T)[0]
    target = tr.frame(*np.array(centers(p.cells)).T)[0]
    keep = (up @ target.T).max(axis=1) < np.cos(buffer/6371.)
    return keep[inverse] & d.valid & ~np.isin(d.area, p.areas)


def spans(p, v):
    """All three gap changes from the same depth-by-era group means."""
    m = p.means(v)
    return m[:, 1::2]-m[:, ::2]


def score(d, p, train, features, preferred):
    """All evaluation areas are absent from every fit.

    Operators map responses to each adjacent change and the full change.
    Fit only within-group deviations; use the training scale throughout.
    """
    if train[p.index].any():
        raise ValueError("locations leaked into training")
    true = spans(p, d.y)
    dims = (p.size, len(d.year))
    ops = {}
    predictions = {"zero": np.zeros((p.size, 3))}
    for label, x in features.items():
        gaps = p.means(x)
        if not np.isfinite(gaps).all():
            raise ValueError(f"missing receiver in {label}")
        diff = gaps[:, 2:]-gaps[:, :-2]
        op = np.zeros(dims)
        pred = np.zeros((p.size, 2))
        for side in (0, 1):
            idx = np.flatnonzero(train & (d.side == side))
            centered = cycle.centered(x[idx], d.cell[idx], d.era[idx])
            change = diff[:, side::2].reshape(2*p.size, -1)
            a = (2*side-1)*cycle.ridge_map(centered, change)
            pred += (a @ d.y[idx]).reshape(p.size, 2)
            op[:, idx] = a.reshape(p.size, 2, -1).sum(axis=1)
        predictions[label] = np.column_stack([pred, pred.sum(axis=1)])
        ops[label] = op
    actual = true[:, -1]-true[:, 0]
    end = {k: v[:, 2] for k,v in predictions.items()}
    out = cycle.assess(p, actual, end)
    out.update(p.info(), regions=len(set(p.clusters)), train_events=int(train.sum()),
               train_cells=len(set(d.cell[train])), observed_gaps_pa=(p.weight @ true).tolist(),
               changes_pa={k: (p.weight @ pred).tolist() for k,pred in predictions.items()})
    out["paired_vs_controls"] = {k: paired(p, actual, end["controls"], v) for k,v in end.items()
                                  if k not in ("zero", "controls")}
    if preferred:
        out["year_shifts"] = cycle.shift_check(d, p, ops["controls"], ops[preferred])
    return out, predictions


def paired(p, actual, base, estimate):
    before, after = (actual-base)**2, (actual-estimate)**2
    diff = np.sqrt(p.draws @ after)-np.sqrt(p.draws @ before)
    return {"increment_pa": p.weight @ (estimate-base),
            "increment_95": cycle.ranges(p.draws @ (estimate-base)),
            "rmse_change_pa": np.sqrt(p.weight @ after)-np.sqrt(p.weight @ before),
            "rmse_change_95": cycle.ranges(diff)}


def fixed_feature(d, p, static, series):
    """Average the transformed transfer over a common set of receivers.

    The same event years are sampled as before. Within a cell and depth
    band each era contributes one third of the receivers. Only evaluation
    features change. This retrospective check uses later mechanisms.
    """
    feature = np.arcsinh(static/10000.)
    by_group = p.means(np.arcsinh(series/10000.))
    typical = by_group.reshape(p.size, 3, 2, len(YEARS)).mean(axis=1)
    idx = p.index
    feature[idx] = typical[p.cell_index, d.side[idx], d.year[idx]-1986]
    return feature


def stress_comparison(d, p, stress, series):
    train = training(d, p, 700.)
    base = d.features()["both"]
    terms = {"controls": base}
    for name, x in stress.items():
        if name != "week":
            terms[name] = np.column_stack([base, np.arcsinh(x/10000.)])
    terms["fixed"] = np.column_stack([base, fixed_feature(d, p, stress["static"], series)])
    out, estimates = score(d, p, train, terms, "static")
    week = stress["week"]
    eligible = train & np.isfinite(week)
    controls = {"controls": base, "week": np.column_stack([base, np.arcsinh(week/10000.)])}
    out["week"], _ = score(d, p, eligible, controls, None)
    return out, estimates


def cells_report(d, p, stress, shear, counts, series, predictions):
    records = []
    gaps = spans(p, d.y)
    static = p.means(stress["static"])/1000
    distortion = p.means(shear)*1e9
    timeline = p.means(series)/1000
    for j, site in enumerate(centers(p.cells)):
        idx = p.index[p.cell_index == j]
        # Give each era's receiver pool equal weight within each depth band.
        fixed = timeline[j].reshape(3, 2, len(YEARS)).mean(axis=0)
        averages = np.array([fixed[:, (YEARS >= lo) & (YEARS <= hi)].mean(axis=1)
                             for lo, hi in geo.ERAS])
        records.append({"center": site, "weight": p.weight[j], "region": int(p.clusters[j]),
                        "counts": p.counts[j].tolist(), "gaps_pa": gaps[j].tolist(),
                        "receiver_cfs_kpa": static[j].reshape(3, 2).tolist(),
                        "shear_nstrain": distortion[j].reshape(3, 2).tolist(),
                        "fixed_kpa": averages.tolist(), "annual_fixed_kpa": fixed.T.tolist(),
                        "source_links": counts[idx].sum(axis=0).tolist(),
                        "changes_pa": {k: predictions[k][j].tolist()
                                       for k in ("controls", "static", "finite")}})
    return records


def campaign_comparison(d, full, stress, radius):
    # Every center gets the same location-only selection rule, including
    # the other regions used to estimate the timing coefficients.
    ids, inv = np.unique(d.cell, return_inverse=True)
    pairs = campaign.select(centers(ids), radius)
    rates = np.array([v["shortening_nstrain_yr"] if v else np.nan for v in pairs])[inv]
    rows = {int(cell): pair for cell, pair in zip(ids, pairs)}
    p = subset(d, [c for c in full.cells if rows[c]])
    train = training(d, full, 700. if radius == 300 else 1050.) & np.isfinite(rates)
    time = d.year-1976.
    x = np.column_stack([d.features()["both"], time])
    step = np.arcsinh(stress["static"]/10000.)
    assumed = rates*time
    terms = {"controls": x, "static": np.column_stack([x, step]),
             "rate": np.column_stack([x, assumed]),
             "joint": np.column_stack([x, step, assumed]),
             "joint_finite": np.column_stack([x, np.arcsinh(stress["finite"]/10000.), assumed])}
    out, pred = score(d, p, train, terms, "joint")
    out["joint_vs_static"] = paired(p, p.change(d.y), pred["static"][:, 2], pred["joint"][:, 2])
    out["retained_weight"] = full.weight[np.isin(full.cells, p.cells)].sum()
    out["pairs"] = []
    for i, (c, center) in enumerate(zip(p.cells, centers(p.cells))):
        row = rows[c]
        out["pairs"].append({**row, "center": center, "weight": p.weight[i],
                             "scenario_midpoint_nstrain": [row["shortening_nstrain_yr"]*(.5*(a+b)-1976)
                                                           for a,b in geo.ERAS],
                             "joint_change_pa": pred["joint"][i, -1]})
    return out


def direct_campaigns(book):
    out = []
    for i, center in enumerate(book["cells"]):
        measures = []
        for j, r in enumerate(book["pairs"]):
            km = r["max_station_km_by_cell"][i]
            if km > 500:
                continue
            # A rate fit across staggered visits cannot be multiplied by
            # the whole campaign length as if the endpoints were measured.
            duration = r["end_year"]-r["start_year"]
            simultaneous = r["timing"] == "common_campaign_years"
            measures.append({"pair_index": j, "distance_km": km,
                             "approx_nstrain": duration*r["shortening_nstrain_yr"] if simultaneous else None,
                             "approx_mm": duration*r["shortening_mm_yr"] if simultaneous else None})
        out.append({"center": center, "measurements": measures})
    return out


def digest(name):
    return hashlib.sha256((STUDY/name).read_bytes()).hexdigest()


def run():
    book, sea = read("campaigns.json"), read("seafloor.json")
    rows = cycle.read(tr.ROOT/".cache/loading/cycle.jsonl")
    d = cycle.Data(rows)
    p, share = original(d)
    if book["cells"] != sea["cells"] or list(map(tuple, book["cells"])) != centers(p.cells):
        raise ValueError("survey geography changed")
    cat = tr.archive()
    stress, shear, counts, series = estimates(rows, d, p, cat)
    out, pred = stress_comparison(d, p, stress, series)
    original_weight = p.weight
    keep = p.clusters[None, :] != np.unique(p.clusters)[:, None]
    renorm = original_weight*keep
    leave = renorm/renorm.sum(axis=1, keepdims=True)
    return {"sha256": {k: digest(k) for k in ["transfer-plan.md", "geodesy-results.json",
                                               "campaigns.json", "seafloor.json"]},
            "gsrm_sha256": campaign.SHA256, "eras": geo.ERAS, "original_weight": share,
            "sources": len(cat.time), "events": len(p.index),
            "source_links": counts[p.index].sum(axis=0).tolist(),
            "targets_with_omissions": int((counts[p.index, 1] > 0).sum()),
            "year_ranges": p.years(d, d.y),
            "leave_region_out_pa": (leave @ p.change(d.y)).tolist(),
            "observed_95": cycle.ranges(p.draws @ p.change(d.y)),
            "stress": out, "cells": cells_report(d, p, stress, shear, counts, series, pred),
            "campaigns": direct_campaigns(book),
            "constant_rate": {str(r): campaign_comparison(d, p, stress, r) for r in (300, 500)},
            "seafloor": rupture.vertical(cat, sea["vertical"][0]),
            "offset_checks": [rupture.offset(cat, r) for r in sea["offsets"]]}


if __name__ == "__main__":
    print(json.dumps(run(), indent=2, allow_nan=False, sort_keys=True))
