"""Eligible clock exposure and geographic matching diagnostics."""
import numpy as np

from panel import OUTPUT, ERA, REGIME, MARGINS, dump, load
from common import areas, components, waves, observed, numeric, ratio, interval, joint_draws, select
from scripts.loading_downdip_pairs import assign


def compare_clocks(x, m, regime, valid):
    """Expected counts under a uniform draw in each eligible receiver-month."""
    output = {}
    q = valid/valid.sum(1, keepdims=True).clip(min=1)
    for area, group in {**areas(x), "external": x.external}.items():
        summary = {}
        for j, label in enumerate(ERA):
            keep = group & (x.era == j) & valid[:, 0] & (valid.sum(1) >= 2)
            block = {"targets": keep.sum(),
                     "unsupported": (group & (x.era == j) & ~keep).sum(),
                     "slots": valid[keep].sum(), "other_clocks": valid[keep, 1:].sum()}
            for side, name in enumerate(REGIME):
                for flag, suffix in ((False, ""), (True, "_neighbor")):
                    eligible = (regime[keep] == side) & valid[keep]
                    if flag:
                        eligible &= x.neighbor[keep]
                    votes = q[keep]*eligible
                    y = m.real[keep]
                    actual = eligible[:, 0]
                    n = actual.sum()
                    expected = votes.sum()
                    others = votes[:, 1:].sum(1)
                    possible = actual & (others > 0.)
                    trial = ratio((votes[:, 1:]*y[:, 1:]).sum(1), others)
                    block[name+suffix] = {
                        "n": n, "expected": expected, "observed_over_expected": numeric(ratio(n, expected)),
                        "cos": numeric(ratio(actual @ y[:, 0], n)),
                        "expected_cos": numeric(ratio((votes*y).sum(), expected)),
                        "n_with_alternatives": possible.sum(),
                        "same_status_leave_event_out_mean": numeric(trial[possible].mean()) if possible.any() else None,
                        "same_status_observed_mean": numeric(y[possible, 0].mean()) if possible.any() else None,
                    }
            np.testing.assert_allclose(sum(block[k]["expected"] for k in REGIME), keep.sum())
            summary[label] = block
        output[area] = summary
    return output


def metrics(x):
    return {"depth_km": (x.depth, 25.), "mw": (x.mw, .5), "coast_km": (x.coast, 50.),
            "t_deg": (x.t, 30.), "p_deg": (x.p, 30.), "body_stations": (x.net[:, 0], 25.),
            "surface_stations": (x.net[:, 1], 50.), "small_prior_12_weeks": (x.activity, 2.),
            "large_prior_12_weeks": (x.large_count, 2.)}


def matchup(x, cases, pool, same_grid=False, strict=None):
    a, b = np.flatnonzero(cases), np.flatnonzero(pool)
    if np.intersect1d(a, b).size:
        raise ValueError("overlapping matching pool")
    # One fault-class mismatch costs the same as one 25 km depth mismatch.
    cost = (x.fault[a, None] != x.fault[b]).astype(float)
    for column, scale in metrics(x).values():
        cost += ((column[a, None] - column[b])/scale)**2
    if same_grid:
        cost[x.slab[a, None] != x.slab[b]] = np.inf
    if strict:
        cost[x.fault[a, None] != x.fault[b]] = np.inf
    if strict == "caliper":
        caps = (25., .5, 100., np.inf, np.inf, 50., 50., 3., 3.)
        for (column, _), cap in zip(metrics(x).values(), caps, strict=True):
            cost[abs(column[a, None]-column[b]) > cap] = np.inf
    row, col = assign(cost)
    left, right = a[row], b[col]
    if not len(row):
        return {"cases": len(a), "pairs": 0}
    def average(seq):
        return {"left": seq[left].mean(), "right": seq[right].mean(),
                "mean_abs_gap": abs(seq[left]-seq[right]).mean()}
    gap = x.cos[left]-x.cos[right]
    pair_data = select(x, cases)
    pair_data = select(pair_data, np.isin(a, left))
    # Resample intact pairs by *case* year, sequence and case slab.
    order = np.argsort(left)
    draws = joint_draws(pair_data, pair_data.slab)
    return {"cases": len(a), "pairs": len(left), "unpaired": len(a)-len(left),
            "same_class": (x.fault[left] == x.fault[right]).sum(),
            "right_grids": len(np.unique(x.slab[right])),
            "rms_distance": np.sqrt(cost[row, col].mean()),
            "balance": {k: average(v) for k, (v, _) in metrics(x).items()},
            "cos": average(x.cos), "negative_right": (x.cos[right] < 0).sum(),
            "mean_paired_gap": gap.mean(),
            "fixed_match_ranges": {key: interval(ratio(w @ gap[order], w.sum(1))) for key, w in draws.items()}}


def match(x):
    seven, ext = x.cases & x.original, x.cases & x.external
    controls = x.external & (x.era == 2) & ~x.small & x.opp
    scores = {}
    for tag, keep in [("all", x.external), *[("omit_"+k, x.slab != k) for k in np.unique(x.slab[x.external])]]:
        scores[tag] = {"seven": matchup(x, seven, ext & keep),
                       "external": matchup(x, ext & keep, controls & keep, True)}
    return {"scale": {k: scale for k, (_, scale) in metrics(x).items()}, "scores": scores}


def run(x):
    m, _, a = waves(components(x))
    ext = x.cases & x.external
    if ext.sum() != 27 or (x.cos[ext] < 0).sum() != 13 or not np.isclose(x.cos[ext].mean(), .07458301685671585):
        raise ValueError("external screen changed")
    exposure = {}
    for width in MARGINS:
        for every, name in ((1, "three_hours"), (8, "same_hour")):
            valid = observed(x, a, width) & (np.arange(x.ok.shape[1]) % every == 0)
            exposure[f"{width}_{name}"] = compare_clocks(x, m, a.real < 0, valid)
    return {"exposure": exposure, "matching": match(x)}


if __name__ == "__main__":
    dump(OUTPUT / "results/exposure.json", run(load()))
