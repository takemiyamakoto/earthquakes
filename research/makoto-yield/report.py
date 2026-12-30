"""Paired gains, ranges and the plan's questions. Usage: report.py [groups]"""

import json
import sys

import numpy as np

import groups
import regional as rg
import run
import stack
import tally
from places import GROUPS, OUT, TMP, ev  # isort: skip
import score as eighth  # noqa: E402

LATE = (2026,)
TREES = ("ridge", "cart", "makoto")
PAIRS = (
    [(k, "one law") for k in rg.KINDS]
    + [("makoto", k) for k in ("depth", "ridge", "cart")]
    + [("ridge", "depth")]
    + [(f"{k} stack", f"{k} of the eighth study") for k in TREES]
    + [("ridge stack", "makoto of the eighth study")]
    + [("makoto stack", f"{k} stack") for k in ("ridge", "cart")]
    + [("mixed stack", "makoto of the eighth study"), ("mixed stack", "ridge stack")]
    + [("makoto stack", "midnight"), ("mixed stack", "midnight")]
)


def read(path):
    with np.load(path) as z:
        return {k: z[k] for k in z.files}


def join(y, mode):
    """Every forecast of one block side by side, midnight first."""
    q = read(TMP / f"score-{mode}-{y}.npz")
    old = read(eighth.path(y, mode))
    np.testing.assert_array_equal(old["days"], q["days"])
    np.testing.assert_array_equal(old["e_day"], q["e_day"])
    np.testing.assert_allclose(old["gain"][0], q["gain"][0], atol=1e-10)
    np.testing.assert_allclose(old["extra"][0], q["extra"][0], atol=1e-10)
    names = ["midnight", "one law", *rg.KINDS]
    gain, extra = [0 * q["gain"][0], *q["gain"]], [0 * q["extra"][0], *q["extra"]]
    for k in TREES:
        j = eighth.MODELS.index(k)
        names.append(f"{k} of the eighth study")
        gain.append(old["gain"][j])
        extra.append(old["extra"][j])
        s = read(TMP / f"stack-{k}-{mode}-{y}.npz")
        np.testing.assert_array_equal(s["e_day"], q["e_day"])
        for i, name in enumerate(stack.WITH[k]):
            names.append(f"{k} stack" if name == k else "mixed stack")
            gain.append(s["gain"][i])
            extra.append(s["extra"][i])
    more = {k: old[k] for k in ("e_mag", "inside", "new", "base", "e_time", "e_cell")}
    return names, q | more | dict(gain=np.array(gain), extra=np.array(extra))


def summary(years, mode):
    names, parts = zip(*(join(y, mode) for y in years))
    names = names[0]
    n = sum(len(q["e_day"]) for q in parts)
    out = dict(events=n, gain={}, expected={}, pairs={})
    for j, k in enumerate(names):
        more = sum(q["extra"][j].sum() for q in parts)
        out["gain"][k] = float((sum(q["gain"][j].sum() for q in parts) - more) / n)
        out["expected"][k] = float(sum(q["base"].sum() for q in parts) + more)
    for a, b in PAIRS:
        out["pairs"][f"{a} - {b}"] = tally.pair(parts, names, a, b)
    return out


def decide(main, late):
    def passes(pair):
        checks = {}
        for mode in ev.MODES:
            q = main[mode]["pairs"][pair]
            checks[f"{mode}: at least 0.005"] = q["gain"] >= 0.005
            checks[f"{mode}: region-quarter range above zero"] = q["region_quarter"][0] > 0
            checks[f"{mode}: two-year range above zero"] = q["two_years"][0] > 0
            checks[f"{mode}: ahead in 2026"] = late[mode]["pairs"][pair]["gain"] > 0
        return checks

    asked = {
        "regional yields help": ["makoto - one law"],
        "the whole forecast is better": ["makoto stack - makoto of the eighth study"],
        "the same, mixed stack": ["mixed stack - makoto of the eighth study"],
        "Makoto is needed": ["makoto - ridge", "makoto - cart"],
    }
    out = {}
    for name, pairs in asked.items():
        checks = {p: passes(p) for p in pairs}
        out[name] = dict(passed=all(all(c.values()) for c in checks.values()), checks=checks)
    return out


def show(out):
    for mode in ev.MODES:
        q = out[mode]
        print(mode, q["events"], {k: round(v, 4) for k, v in q["gain"].items()})
        print("  expected", {k: round(v) for k, v in q["expected"].items()})
        for k, v in q["pairs"].items():
            won = sum(x > 0 for x in v["years"].values())
            print("  ", k.ljust(48), f"{v['gain']:+.5f}", np.round(v["region_quarter"], 5), np.round(v.get("two_years", []), 5), f"{won}/{len(v['years'])}", f"{v['without_largest']:+.5f}")


def dropped():
    """What each group adds, and what is left with an older record or no signal."""
    out = {}
    for mode in ev.MODES:
        out[mode] = {}
        for variant in groups.VARIANTS:
            parts = []
            for y in tally.REPLAY:
                q, g = read(TMP / f"score-{mode}-{y}.npz"), read(groups.path(y, mode, variant))
                parts.append(q | dict(gain=np.vstack((q["gain"], g["gain"])), extra=np.concatenate((q["extra"], g["extra"]))))
            names = ["one law", *rg.KINDS, *(f"{k} refit" for k in groups.KINDS)]
            for k in groups.KINDS:
                pair = (k, f"{k} refit") if variant in GROUPS else (f"{k} refit", "one law")
                out[mode][f"{variant}, {k}"] = tally.pair(parts, names, *pair)
    for k in groups.KINDS:
        p = {v: out["prompt"][f"{v}, {k}"]["p"] for v in GROUPS}
        top = 0.0
        for i, v in enumerate(sorted(p, key=p.get)):
            top = max(top, min(1, p[v] * (len(p) - i)))
            out["prompt"][f"{v}, {k}"]["holm"] = top
    for mode in out:
        for name, v in out[mode].items():
            won = sum(x > 0 for x in v["years"].values())
            print(mode, name.ljust(18), f"{v['gain']:+.5f}", np.round(v["region_quarter"], 5), np.round(v["two_years"], 5), f"{won}/12", "holm", round(v["holm"], 4) if "holm" in v else "-")
    return out


if __name__ == "__main__":
    run.verify()
    if sys.argv[1:] == ["groups"]:
        run.write(OUT / "groups.json", dropped())
    else:
        main, late = ({m: summary(years, m) for m in ev.MODES} for years in (tally.REPLAY, LATE))
        run.write(OUT / "replay.json", main)
        run.write(OUT / "extension.json", late)
        show(main)
        show(late)
        verdict = decide(main, late)
        run.write(OUT / "verdict.json", verdict)
        for name, v in verdict.items():
            missed = [f"{p}, {c}" for p, cs in v["checks"].items() for c, ok in cs.items() if not ok]
            print(name, "PASSED" if v["passed"] else "NOT SHOWN", missed)
