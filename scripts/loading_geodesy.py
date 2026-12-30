"""Revisit the ocean timing reversal in exactly the 17 original cells.

Use the pinned annual GNSS baseline summaries, the campaign model ledger,
the slow-slip catalog screens and the previous study's local cycle.jsonl.
No station outside the specified radius replaces a missing observation.
"""
import hashlib
import json
from statistics import median

import numpy as np

if __package__:
    from . import loading_cycle as cycle, loading_gps as gps, loading_slow as slow
else:
    import loading_cycle as cycle, loading_gps as gps, loading_slow as slow

STUDY = gps.STUDY
ERAS = ((1986, 1999), (2000, 2013), (2014, 2025))
ALL = (0, 1, 2)


def fixed_map(data):
    p = cycle.Panel(data, data.valid, data.era, 3)
    old = json.loads((STUDY / "cycle-results.json").read_text())["three_eras"]
    observed = p.describe(data.y)
    if (p.size != 17 or p.info()["events"] != old["events"]
            or not np.allclose(observed["means"], old["means"], rtol=0., atol=1e-6)):
        raise ValueError("earlier six-group ocean comparison changed")
    return p


def epochs(series, column=0):
    """Use only rates with both endpoints in the same era."""
    return [{int(y): record[column] for y, record in series.items()
             if lo < int(y) <= hi and record[column] is not None} for lo, hi in ERAS]


def candidates(center, stations, pairs, radius):
    """Station identity stays fixed, even if another series starts next door."""
    distances = {k: gps.distance(center, v["position"]) for k, v in stations.items()}
    nearby = sorted(k for k, d in distances.items() if d <= radius)
    def order(name):
        d = [distances[k] for k in name.split("-")]
        return max(d), sum(d), name
    names = [k for k in pairs if order(k)[0] <= radius]
    return nearby, sorted(names, key=order)


def cell_response(data, idx, periods, annual, lagged):
    # A single station pair per cell. Lagged means use only whole years
    # ending before the target calendar year. Both depth bands must exist.
    gaps, counts, rates = [], [], []
    for era in periods:
        sides, y, x = [], [], []
        for side in (0, 1):
            target = idx[(data.era[idx] == era) & (data.side[idx] == side)]
            if lagged:
                target = np.array([i for i in target if data.year[i]-1 in annual[era]], dtype=int)
            if not len(target):
                return None
            sides.append(len(target))
            y.append(data.y[target].mean())
            if lagged:
                x.append(np.mean([annual[era][data.year[i]-1] for i in target]))
        gaps.append(y[1]-y[0])
        counts.append(sides)
        rates.append(np.mean(x) if lagged else median(annual[era].values()))
    return counts, gaps, rates


def choose(data, panel, i, names, pairs, periods, minimum, column, lagged):
    idx = panel.index[panel.cell_index == i]
    for name in names:
        pair = pairs[name]
        annual = epochs(pair["rates"], 4 if lagged else column)
        if min(len(annual[e]) for e in periods) < minimum:
            continue
        result = cell_response(data, idx, periods, annual, lagged)
        if result is None:
            continue
        counts, gaps, speeds = result
        # 1 mm / 1 km = 1e-6. Positive = shortening in nanostrain/year.
        strain = [1000.*x/pair["km"] for x in speeds]
        return {"cell": i, "pair": name, "length_km": pair["km"],
                "rate_years": [sorted(annual[e]) for e in periods],
                "shortening_mm_yr": speeds, "shortening_nstrain_yr": strain,
                "events": counts, "gaps_pa": gaps}
    return None


def clusters(selected, areas):
    """Never split a chain of shared stations or enclosing 5° areas."""
    parent = list(range(len(selected)))
    def root(k):
        while parent[k] != k:
            k = parent[k]
        return k
    seen = {}
    for i, row in enumerate(selected):
        for key in [int(areas[row["cell"]]), *row["pair"].split("-")]:
            if key in seen:
                parent[root(i)] = root(seen[key])
            seen[key] = i
    return np.array([root(i) for i in range(len(parent))])


def predict(x, y, w, group):
    """Hold out the full connected region. Compare a slope through zero
    with both no change and a constant fitted on identical training cells.
    """
    if len(set(group)) < 3:
        return None
    estimates = {"zero": np.zeros_like(y), "constant": np.empty_like(y), "strain": np.empty_like(y)}
    for g in np.unique(group):
        fit = group != g
        total = np.sum(w[fit]*x[fit]**2)
        if total < 1e-12:
            return None
        slope = np.sum(w[fit]*x[fit]*y[fit])/total
        estimates["strain"][~fit] = x[~fit]*slope
        estimates["constant"][~fit] = np.average(y[fit], weights=w[fit])
    # Conditional on the slopes. The independent units here are regions,
    # not the number of cells, daily GPS positions, or earthquakes.
    draws = cycle.bootstrap(group, w)
    sq = {k: (y-v)**2 for k, v in estimates.items()}
    out = {k: {"change_pa": w @ v, "rmse_pa": np.sqrt(w @ sq[k])} for k, v in estimates.items()}
    for key in ("constant", "zero"):
        out["strain"]["delta_vs_"+key] = {
            "rmse_pa": out["strain"]["rmse_pa"] - out[key]["rmse_pa"],
            "spatial_95": cycle.ranges(np.sqrt(draws @ sq["strain"]) - np.sqrt(draws @ sq[key]))}
    return out


def compare(data, panel, names, pairs, periods=ALL, minimum=2, column=0, lagged=False):
    chosen = [choose(data, panel, i, options, pairs, periods, minimum, column, lagged)
              for i, options in enumerate(names)]
    selected = [row for row in chosen if row is not None]
    result = {"eras": periods, "minimum_years": minimum, "lagged": lagged,
              "offset_screen": column == 0, "cells": len(selected),
              "original_weight": 0., "regions": 0, "selected": selected,
              "gaps_pa": None, "change_pa": None, "prediction": None}
    if not selected:
        return result
    w = panel.weight[[s["cell"] for s in selected]]
    result["original_weight"] = w.sum()
    w = w/w.sum()
    group = clusters(selected, panel.areas)
    for g, row in zip(group, selected):
        row["region"] = int(g)
    result["regions"] = len(set(group))
    y = np.array([s["gaps_pa"] for s in selected])
    x = np.array([s["shortening_nstrain_yr"] for s in selected])
    result.update(gaps_pa=(w @ y).tolist(), change_pa=w @ (y[:, -1]-y[:, 0]),
                  prediction=predict(x[:, -1]-x[:, 0], y[:, -1]-y[:, 0], w, group))
    return result


def patch_rate(record):
    """Keep spatial ranges distinct from statistics on specific patches."""
    c, v = record["coupling_fraction"], record["convergence_mm_year"]
    rate = record["slip_deficit_mm_year"]
    if c is not None and v is not None:
        if not 0 <= c[0] <= c[1] <= 1 or not 0 <= v[0] <= v[1]:
            raise ValueError("invalid locking or convergence interval")
        implied = [a*b for a, b in zip(c, v)]
        if rate is not None and rate != implied:
            raise ValueError("inconsistent modeled slip-deficit rate")
        return implied
    return rate


def deficit_mm(lo, hi, loading, releases):
    """Integrate a same-patch scalar slip budget over [lo,hi) in years.

    Loading must be a resolved coupled rate, exclusive of transient releases.
    A complete release record may be empty. A missing one must be None.
    Negative net deficit increments are allowed.
    """
    if releases is None or loading is None:
        return None
    if hi <= lo or not all(year in loading for year in range(lo, hi)):
        return None
    return sum(loading[y] for y in range(lo, hi)) - sum(mm for time, mm in releases if lo <= time < hi)


def inputs(panel, book, snapshots, events, points):
    centers = [[int(c//360 - 90), int((c % 360 + 180) % 360 - 180)] for c in panel.cells]
    if centers != book["cells"]:
        raise ValueError("geodesy map changed")
    cells = []
    for i, center in enumerate(centers):
        relevant = [r for r in snapshots if r["cell"] == center]
        coverage = slow.nearby(events, *center, points=points)
        # A single campaign estimate or an undated SSE count does not
        # supply an annual loading history or a complete release catalog.
        loading = releases = None
        for r in relevant:
            if r.get("annual_exclusive_mm_yr") is not None:
                loading = {int(k): v for k, v in r["annual_exclusive_mm_yr"].items()}
                releases = r.get("complete_resolved_releases")
        cells.append({"center": center, "id": i, "weight": panel.weight[i],
                      "events": panel.counts[i].tolist(), "slow": coverage,
                      "patch_models": [{"source": r["source"], "mm_yr": patch_rate(r),
                                        "statistic": r["statistic"]} for r in relevant],
                      "slip_deficit_change_mm": [deficit_mm(a, b+1, loading, releases) for a,b in ERAS]})
    return cells


def support_audit(cells, fit):
    """Post-inspection split of the *original* first-to-last difference.
    Keep every cell's six-group weight in the additive contributions.
    """
    subset = {row["cell"] for row in fit["selected"]}
    output = {"post_inspection": True}
    for name, inside in (("with_later_pair", True), ("without_later_pair", False)):
        rows = [r for r in cells if (r["id"] in subset) == inside]
        weight = sum(r["weight"] for r in rows)
        contributions = [sum(r["weight"] * r["gaps_pa"][i] for r in rows) for i in ALL]
        total = contributions[-1] - contributions[0]
        output[name] = {"cells": len(rows), "weight": weight, "contribution_pa": total,
                        "gaps_pa": [x/weight for x in contributions] if weight else None,
                        "change_pa": total/weight if weight else None}
    return output


def displacement_audit(comparisons, pairs):
    """Follow the original regional pairs through the actual transitions."""
    result = {}
    for key in ("all", "later"):
        for s in comparisons[key]["selected"]:
            name = s["pair"]
            if name in result:
                continue
            pair = pairs[name]
            result[name] = [
                {**r, "shortening_nstrain": 1000*r["shortening_mm"]/pair["km"]}
                for r in pair["boundary_displacements"]]
    return {"post_inspection": True, "regional_pairs": result}


def tonga_check(data, panel, cells, book, rates):
    """Keep this GPS transient separate from confirmed slow-slip sources."""
    position = book["stations"]["TONG"]["position"]
    km, i = min((gps.distance(position, c["center"]), c["id"]) for c in cells)
    idx = panel.index[panel.cell_index == i]
    # Only full target years inside the conservative transient window.
    during = idx[(data.year[idx] >= 2010) & (data.year[idx] <= 2012)]
    others = [c for c in cells if c["id"] != i]
    w = [c["weight"] for c in others]
    change = np.average([c["gaps_pa"][-1]-c["gaps_pa"][0] for c in others], weights=w)
    return {"post_inspection": True, "site": "TONG", "east_motion": rates,
            "nearest_cell": i, "distance_km": km, "years": [2010, 2012],
            "events": np.bincount(data.side[during], minlength=2).tolist(),
            "change_without_nearest_cell_pa": change}


def run():
    data = cycle.Data(cycle.read(gps.ROOT / ".cache/loading/cycle.jsonl"))
    panel = fixed_map(data)
    book = json.loads(gps.MANIFEST.read_text())
    baselines = json.loads((STUDY / "gps-baselines.json").read_text())
    pairs = baselines["pairs"]
    coupling = json.loads((STUDY / "coupling.json").read_text())
    events, points = slow.read(), slow.footprint()
    cells = inputs(panel, book, coupling["constraints"], events, points)
    values = panel.means(data.y)
    for cell, y in zip(cells, values):
        cell["gaps_pa"] = (y[1::2]-y[::2]).tolist()
    result = {"plan_sha256": hashlib.sha256((STUDY / "geodesy-plan.md").read_bytes()).hexdigest(),
              "eras": ERAS, "cells": cells, "original": {**panel.info(), **panel.describe(data.y)},
              "stations": len(book["stations"]), "pairs": len(pairs),
              "accepted_station_days": sum(r[2] for r in baselines["stations"].values() if r),
              "slow": slow.summary(events, points),
              "joint_cells": sum(all(v is not None for v in r["slip_deficit_change_mm"]) for r in cells)}
    for radius in (300, 500):
        options = []
        for c in cells:
            stations, names = candidates(c["center"], book["stations"], pairs, radius)
            c[str(radius)] = {"stations": stations, "supported_pairs_by_era": [
                sum(len(epochs(pairs[k]["rates"])[i]) >= 2 for k in names) for i in ALL]}
            options.append(names)
        result[str(radius)] = {}
        for key, eras in [("all", ALL), ("endpoints", (0, 2)), ("later", (1, 2))]:
            for variant, kw in [("", {}), ("_one_year", {"minimum": 1}),
                                ("_raw", {"column": 1}), ("_prior", {"lagged": True})]:
                result[str(radius)][key+variant] = compare(data, panel, options, pairs, eras, **kw)
    result["support_audit"] = support_audit(cells, result["500"]["later"])
    result["displacement_audit"] = displacement_audit(result["500"], pairs)
    result["tonga_check"] = tonga_check(data, panel, cells, book, baselines["tonga_check"])
    return result


if __name__ == "__main__":
    print(json.dumps(run(), sort_keys=True, indent=2, allow_nan=False))
