"""How often statements come true, how often they are made, and paired scores.

    report.py          2014-26, after the lock
    report.py early    1998-2013, for looking before the lock
"""

import json
import sys

import numpy as np
from scipy.optimize import minimize

import forecast as fc
import study
import watch as wt
from watch import OUT, TMP  # isort: skip

DRAWS = 4000
SURE = 0.9
PAIRS = (
    ("place", "size"),
    ("watch", "size"),
    ("both", "watch"),
    ("both", "place"),
    ("ridge", "both"),
    ("cart", "both"),
    ("makoto", "both"),
    ("makoto", "ridge"),
    ("makoto", "cart"),
    ("makoto", "watch"),
    ("makoto", "size"),
)


def load(years, name=""):
    parts = []
    for y in years:
        with np.load(TMP / f"block-{name}{y}.npz") as z:
            q = {k: z[k] for k in z.files}
        n = len(q["y"])
        parts.append(q | dict(six=np.full(n, float(q["six"])), block=np.full(n, y)))
    return {k: np.concatenate([q[k] for q in parts]) for k in parts[0]}


def logit(p):
    p = np.clip(p, 1e-4, 1 - 1e-4)
    return np.log(p / (1 - p))


def straighten(p, hit):
    """Slope and offset in log odds, held near one and zero by a weak prior."""

    def loss(v):
        z = v[0] + v[1] * logit(p)
        return np.logaddexp(0, np.where(hit, -z, z)).sum() + 0.5 * (v[0] ** 2 + (v[1] - 1) ** 2) / 0.25

    return minimize(loss, [0.0, 1.0]).x


def chances(q, kind, past, goal="y"):
    """Chance of at least one event, straightened on earlier blocks only."""
    raw = lambda d: 1 - fc.none(*d[kind].T, d["six"] if goal == "y6" else 1.0)
    p, old = raw(q), raw(past)
    out = np.empty(len(p))
    for y in np.unique(q["block"]):
        # Only sequences whose last window had closed when the block began.
        use = past["t"] + wt.ISSUES[-1] + wt.SPAN < wt.ev.a.daynum(y)
        a, b = straighten(old[use], past[goal][use] > 0) if use.any() else (0.0, 1.0)
        mine = q["block"] == y
        out[mine] = 1 / (1 + np.exp(-(a + b * logit(p[mine]))))
    return out


def clusters(q):
    """20 degree regions by year."""
    c = wt.pl.quakes()[q["id"]]
    key = (np.floor((c[:, 1] + 90) / 20) * 18 + np.floor((c[:, 2] + 180) / 20)) * 100 + wt.year(q["t"]) - 1990
    return np.unique(key, return_inverse=True)[1]


def weights(q):
    row = clusters(q)
    n = row.max() + 1
    rng = np.random.default_rng(12)
    draw = np.array([np.bincount(rng.integers(n, size=n), minlength=n) for _ in range(DRAWS)], np.float32)
    return row, n, draw


def ratio(top, bottom, w):
    """A ratio of sums with its 95% range over resampled clusters."""
    row, n, draw = w
    a, b = (draw @ np.bincount(row, v, minlength=n) for v in (top, bottom))
    with np.errstate(invalid="ignore", divide="ignore"):
        r = a / b
    return dict(value=float(np.sum(top) / max(np.sum(bottom), 1e-9)), low=float(np.nanquantile(r, 0.025)), high=float(np.nanquantile(r, 0.975)))


def ranks(q, kind):
    v = np.random.default_rng(5).random(len(q["y"]))
    m, r = q[kind].T
    return fc.below(q["y"] - 1, m, r) + v * np.exp(fc.score(q["y"], m, r))


def said(p, hit, w):
    """Statements made at 90%, and how many came true."""
    yes, no = p >= SURE, p <= 1 - SURE
    right = (yes & hit) | (no & ~hit)
    one = np.ones(len(p))
    return dict(
        forecasts=len(p),
        spoke=int((yes | no).sum()),
        share=ratio((yes | no) * one, one, w),
        right=ratio(right * one, (yes | no) * one, w),
        yes=dict(said=int(yes.sum()), true=int((yes & hit).sum()), **ratio((yes & hit) * one, yes * one, w)),
        no=dict(said=int(no.sum()), true=int((no & ~hit).sum()), **ratio((no & ~hit) * one, no * one, w)),
        stated=float(np.where(yes, p, 1 - p)[yes | no].mean()) if (yes | no).any() else None,
        brier=float(((p - hit) ** 2).mean()),
    )


def bands(p, hit):
    edges = np.array([0, 0.02, 0.05, 0.1, 0.2, 0.3, 0.5, 0.7, 0.9, 1.0001])
    at = np.searchsorted(edges, p, side="right") - 1
    return [dict(low=float(edges[k]), high=float(min(edges[k + 1], 1)), n=int((at == k).sum()), stated=float(p[at == k].mean()), came_true=float(hit[at == k].mean())) for k in range(9) if (at == k).any()]


def assess(q, past):
    w = weights(q)
    out = dict(rows=len(q["y"]), main_shocks=len(np.unique(q["id"])), pairs={}, by_issue={}, models={})
    s = {k: fc.score(q["y"], *q[k].T) for k in fc.MODELS}
    one = np.ones(len(q["y"]))
    for a, b in PAIRS:
        d = s[a] - s[b]
        years = {int(y): round(float(d[q["block"] == y].mean()), 5) for y in np.unique(q["block"])}
        out["pairs"][f"{a} - {b}"] = ratio(d, one, w) | dict(blocks=years)
        out["by_issue"][f"{a} - {b}"] = {f"{i * 24:g} h": ratio(d * (q["issue"] == i), one * (q["issue"] == i), w) for i in wt.ISSUES}
    hit, six = q["y"] > 0, q["y6"] > 0
    for k in fc.MODELS:
        p, u = chances(q, k, past), ranks(q, k)
        r = said(p, hit, w)
        r["by_issue"] = {f"{i * 24:g} h": dict(n=int((j := q["issue"] == i).sum()), yes=int((p[j] >= SURE).sum()), yes_true=int(hit[j & (p >= SURE)].sum()), no=int((p[j] <= 1 - SURE).sum()), no_true=int((~hit[j & (p <= 1 - SURE)]).sum())) for i in wt.ISSUES}
        r["inside"] = ratio((abs(u - 0.5) <= 0.4) * one, one, w)
        r["expected"], r["recorded"] = float(q[k][:, 0].sum()), float(q["y"].sum())
        r["bands"] = bands(p, hit)
        z = chances(q, k, past, "y6")
        r["six"] = dict(bands=bands(z, six), brier=float(((z - six) ** 2).mean()), base=float(six.mean()))
        out["models"][k] = r
    spoke = {k: (abs(chances(q, k, past) - 0.5) >= SURE - 0.5) * one for k in ("size", "watch", "makoto", "ridge", "cart")}
    out["speaks more"] = {f"makoto / {k}": ratio(spoke["makoto"], spoke[k], w) for k in spoke if k != "makoto"}
    return out


def decide(a):
    m, pair = a["models"]["makoto"], a["pairs"]
    checks = {
        "reliable": {
            "statements right at least 90%": m["right"]["value"] >= 0.9,
            "their lower bound at least 85%": m["right"]["low"] >= 0.85,
            "yes right at least 85%": m["yes"]["value"] >= 0.85,
            "no right at least 85%": m["no"]["value"] >= 0.85,
            "75 to 85% inside the 80% interval": 0.75 <= m["inside"]["value"] <= 0.85,
        },
        "useful": {
            "speaks 1.25 times as often as size": a["speaks more"]["makoto / size"]["value"] >= 1.25,
            "lower bound above one": a["speaks more"]["makoto / size"]["low"] > 1,
            "0.01 over watch": pair["makoto - watch"]["value"] >= 0.01,
            "lower bound above zero": pair["makoto - watch"]["low"] > 0,
        },
        "Makoto needed": {f"{t} over {k}": (pair[f"makoto - {k}"]["value"] >= 0.005 if t == "0.005" else pair[f"makoto - {k}"]["low"] > 0) for k in ("ridge", "cart") for t in ("0.005", "lower bound")},
    }
    return {k: dict(passed=all(v.values()), checks={n: bool(c) for n, c in v.items()}) for k, v in checks.items()}


def show(a):
    f = lambda d: f"{d['value']:+.4f} [{d['low']:+.4f}, {d['high']:+.4f}]"
    print(a["rows"], "forecasts for", a["main_shocks"], "main shocks")
    for k, v in a["pairs"].items():
        won = sum(x > 0 for x in v["blocks"].values())
        print("  ", k.ljust(16), f(v), f"{won}/{len(v['blocks'])}", "|", "  ".join(f"{i} {x['value']:+.4f}" for i, x in a["by_issue"][k].items()))
    for k, m in a["models"].items():
        print("  ", k.ljust(7), f"spoke {m['spoke']} ({m['share']['value']:.3f}) right {m['right']['value']:.3f} [{m['right']['low']:.3f}, {m['right']['high']:.3f}] yes {m['yes']['true']}/{m['yes']['said']} no {m['no']['true']}/{m['no']['said']} inside {m['inside']['value']:.3f} brier {m['brier']:.4f} expected {m['expected']:.0f}/{m['recorded']:.0f} six brier {m['six']['brier']:.4f}")
    print("   speaks more", {k: f(v) for k, v in a["speaks more"].items()})


if __name__ == "__main__":
    early = sys.argv[1:] == ["early"]
    past = load(study.EARLY)
    if early:
        show(assess(past, past))
        raise SystemExit
    study.verify()
    late = load(study.LATE)
    everything = {k: np.concatenate((past[k], late[k])) for k in past}
    result = assess(late, everything)
    study.write(OUT / "scores.json", result)
    show(result)
    verdict = decide(result)
    study.write(OUT / "verdict.json", verdict)
    for k, v in verdict.items():
        print(k, "PASSED" if v["passed"] else "NOT SHOWN", [n for n, c in v["checks"].items() if not c])
    other = {}
    for name, years in (("provisional", study.LATE), ("recorded", (2026,))):
        q = load(years, f"{name}-")
        other[name] = assess(q, everything)
        if name == "recorded":
            other["revised 2026"] = assess({k: v[late["block"] == 2026] for k, v in late.items()}, everything)
    study.write(OUT / "other-reports.json", other)
    for k, v in other.items():
        print("\n" + k)
        show(v)
