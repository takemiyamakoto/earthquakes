"""Totals, paired ranges and the decision written in PLAN.md."""

import itertools
import json
import sys

import numpy as np

import score
from events import MODES, NR, OUT

PHASES = dict(dev=(2012,), replay=tuple(range(2014, 2026, 2)), extension=(2026,))
ALL = ("midnight", *score.MODELS)
PAIRS = [
    ("updated", "midnight"),
    ("makoto", "midnight"),
    ("ridge", "updated"),
    ("cart", "updated"),
    ("makoto", "updated"),
    ("makoto", "ridge"),
    ("makoto", "cart"),
]
QUARTER = 91.3125


def load(years, mode):
    parts = []
    for y in years:
        with np.load(score.path(y, mode)) as z:
            parts.append({k: z[k] for k in z.files})
    return parts


def blocks(parts):
    """Gain over midnight and events by quarter and region, for every model."""
    gains, events, when = [], [], []
    for q in parts:
        quarter, row = np.unique((q["days"] / QUARTER).astype(int), return_inverse=True)
        e_row = row[q["e_day"] - q["days"][0]]
        size = (len(quarter), NR)
        at = e_row * NR + q["e_region"]
        g = np.zeros((len(ALL), *size))
        for j in range(len(score.MODELS)):
            g[j + 1] = np.bincount(at, q["gain"][j], minlength=size[0] * NR).reshape(size)
            np.subtract.at(g[j + 1], row, q["extra"][j])
        gains.append(g)
        events.append(np.bincount(at, minlength=size[0] * NR).reshape(size))
        when.append(quarter)
    return gains, events


def ranges(d, n):
    """95% ranges of a paired gain per event under two kinds of resampling."""
    flat, count = np.concatenate([x.ravel() for x in d]), np.concatenate([x.ravel() for x in n])
    rng = np.random.default_rng(3)
    draws = np.empty(2000)
    for k in range(len(draws)):
        w = np.bincount(rng.integers(len(flat), size=len(flat)), minlength=len(flat))
        draws[k] = w @ flat / (w @ count)
    out = dict(region_quarter=np.quantile(draws, [0.025, 0.975]).tolist())
    if len(d) == 6:
        picks = np.array(list(itertools.product(range(6), repeat=6)))
        a, b = np.array([x.sum() for x in d]), np.array([x.sum() for x in n])
        out["two_years"] = np.quantile(a[picks].sum(1) / b[picks].sum(1), [0.025, 0.975]).tolist()
    return out


def by_year(parts, j, i):
    out = {}
    for q in parts:
        year = (np.asarray(q["days"], "datetime64[D]").astype("datetime64[Y]").astype(int)) + 1970
        e_year = year[q["e_day"] - q["days"][0]]
        full = np.vstack([np.zeros(len(e_year)), q["gain"]])
        more = np.concatenate([np.zeros((1, len(year))), q["extra"].sum(2)])
        for y in np.unique(year):
            e = e_year == y
            total = (full[j] - full[i])[e].sum() - (more[j] - more[i])[year == y].sum()
            out[str(y)] = float(total / e.sum())
    return out


def summary(years, mode):
    parts = load(years, mode)
    gains, events = blocks(parts)
    n = int(sum(e.sum() for e in events))
    cat = {k: np.concatenate([q[k] for q in parts], axis=-1) for k in ("gain", "still")}
    line = {k: np.concatenate([q[k] for q in parts]) for k in ("e_mag", "new", "inside", "above")}
    base = sum(q["base"].sum() for q in parts)
    due = {"midnight": float(base)}
    for j, k in enumerate(score.MODELS):
        due[k] = float(base + sum(q["extra"][j].sum() for q in parts))
    out = dict(
        events=n,
        issues=int(sum(len(q["days"]) for q in parts)),
        expected=due,
        gain={k: float(sum(g[j].sum() for g in gains) / n) for j, k in enumerate(ALL)},
        pairs={},
    )
    for a, b in PAIRS:
        j, i = ALL.index(a), ALL.index(b)
        d = [g[j] - g[i] for g in gains]
        years_won = by_year(parts, j, i)
        whole = np.concatenate([x.ravel() for x in d])
        count = np.concatenate([x.ravel() for x in events])
        top = int(np.argmax(count))
        out["pairs"][f"{a} - {b}"] = dict(
            gain=float(whole.sum() / n),
            **ranges(d, events),
            years=years_won,
            without_busiest=float((whole.sum() - whole[top]) / (n - count[top])),
            busiest_events=int(count[top]),
        )
    # Where the gain comes from. Log terms only, as exposure has no single event.
    groups = {
        "a report nearby supplies at least a fifth of the rate": line["inside"],
        "a report nearby supplies less": line["new"] & ~line["inside"],
        "no report nearby since midnight": ~line["new"],
        "M6 and above": line["e_mag"] >= 6,
        "M6 and above, no report nearby": (line["e_mag"] >= 6) & ~line["new"],
    }
    out["groups"] = {
        name: dict(events=int(w.sum()), log_gain={k: float(cat["gain"][j][w].mean()) for j, k in enumerate(score.MODELS[:4])})
        for name, w in groups.items()
    }
    out["captured"] = {
        name: {str(area): int((line["above"][:, j] < area).sum()) for area in score.AREAS}
        for j, name in enumerate(score.RANKED)
    }
    bands = sum(q["bands"] for q in parts)
    names = ("updated", *score.le.KINDS)
    out["bands"] = dict(edges=score.EDGES.tolist(), **{k: bands[j].tolist() for j, k in enumerate(names)})
    return out


def decide(main, late):
    """The two questions of the plan."""

    def passes(pair, least):
        checks = {}
        for mode in MODES:
            q = main[mode]["pairs"][pair]
            checks[f"{mode}: at least {least}"] = q["gain"] >= least
            checks[f"{mode}: region-quarter range above zero"] = q["region_quarter"][0] > 0
            checks[f"{mode}: two-year range above zero"] = q["two_years"][0] > 0
            checks[f"{mode}: ahead in 2026"] = late[mode]["pairs"][pair]["gain"] > 0
        return checks

    first = passes("updated - midnight", 0.05)
    second = {b: passes(f"makoto - {b}", 0.005) for b in ("updated", "ridge", "cart")}
    return dict(
        updating=dict(passed=all(first.values()), checks=first),
        makoto=dict(passed=all(all(c.values()) for c in second.values()), checks=second),
    )


def show(out):
    for mode in MODES:
        q = out[mode]
        print(mode, q["events"], "events", {k: round(v, 5) for k, v in q["gain"].items()})
        print("  expected", {k: round(v) for k, v in q["expected"].items()})
        for k, v in q["pairs"].items():
            won = sum(x > 0 for x in v["years"].values())
            print("  ", k, round(v["gain"], 5), np.round(v["region_quarter"], 5), np.round(v.get("two_years", []), 5), f"{won}/{len(v['years'])}", round(v["without_busiest"], 5))
        for k, v in q["groups"].items():
            print("  ", k, v["events"], {a: round(b, 4) for a, b in v["log_gain"].items()})
        print("  captured", q["captured"])


if __name__ == "__main__":
    phase = sys.argv[1]
    if phase == "verdict":
        read = [json.loads((OUT / f"{k}.json").read_text()) for k in ("replay", "extension")]
        result = decide(*read)
        (OUT / "verdict.json").write_text(json.dumps(result, indent=1) + "\n")
        print(json.dumps(result, indent=1))
    else:
        result = {m: summary(PHASES[phase], m) for m in MODES}
        if phase != "dev":
            (OUT / f"{phase}.json").write_text(json.dumps(result, indent=1) + "\n")
        show(result)
