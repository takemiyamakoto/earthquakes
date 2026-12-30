"""Post hoc overlap and control-clock contamination checks."""
import numpy as np

from panel import OUTPUT, dd, dump, load, pairs
from common import select
from intensity import columns, design, run_fit, metrics
from exposure import matchup


def recheck(x):
    """Remove possible ComCat counterparts from that receiver's trial clocks."""
    com = dd.m.com.catalog()
    source = com[(com[:, 4] >= 4.) & (com[:, 4] < 4.75)]
    stations = pairs.frame(*source[:, 1:3].T)[:, 0]
    clean = x.neighbor.copy()
    possible = np.zeros(len(x.time), int)
    for i, t in enumerate(x.time):
        a, b = np.searchsorted(source[:, 0], [t-40, t+32])
        nearby = ((stations[a:b] @ x.up[i]) >= np.cos(50/6371)) & (abs(source[a:b, 3]-x.depth[i]) <= 25.)
        times = source[a:b, 0][nearby]
        suspect = abs(times - t) <= 90/86400.
        possible[i] = suspect.sum()
        times = times[~suspect]
        slots = x.trial[i]
        clean[i] = np.searchsorted(times, slots-7) < np.searchsorted(times, slots-10/1440.)
    np.testing.assert_array_equal(clean[:, 0], x.small)
    if (clean & ~x.neighbor).any():
        raise ValueError("new links after removal")
    return clean, possible


def run(x):
    clean, matches = recheck(x)
    affected = (clean != x.neighbor) & x.ok
    report = {}
    for tag, mask in (("eleven", x.original), ("local", x.local), ("external", x.external)):
        row = {"n": mask.sum(), "possible_self_matches": matches[mask].sum(),
               "receivers": affected[mask].any(1).sum(), "slots_changed": affected[mask].sum(),
               "total_slots": x.ok[mask].sum(), "case_receivers": affected[mask & x.cases].any(1).sum()}
        report[tag] = row
    # Rerun only affected groups with fixed hyperparameters.
    for tag, mask in (("eleven", x.original), ("external", x.external)):
        if not report[tag]["slots_changed"]:
            continue
        group = select(x, mask)
        group.neighbor = clean[mask]
        orig = tag == "eleven"
        fields, align = columns(group, orig)
        scores = []
        for key in ("neighbor", "continuous"):
            gain, _ = run_fit(group, orig, design(group, fields, align, key), group.ok, f"{tag}_{key}")
            scores.append(gain)
        report[tag]["clean_gain_vs_neighbor"] = metrics(group, orig, scores[1]-scores[0])
    return report


def support(x):
    seven, ext = x.cases & x.original, x.cases & x.external
    controls = x.external & (x.era == 2) & ~x.small & x.opp
    return {mode: {"seven": matchup(x, seven, ext, strict=mode),
                   "external": matchup(x, ext, controls, True, mode)} for mode in ("class", "caliper")}


if __name__ == "__main__":
    panel = load()
    overlap = support(panel)
    dump(OUTPUT / "results/overlap.json", overlap)
    result = run(panel)
    dump(OUTPUT / "results/quality.json", result)
