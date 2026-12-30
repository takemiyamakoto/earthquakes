"""Descriptive tables, written after the lock. Nothing is fitted or chosen here.

Aftershocks are attributed to reports with the single law's own shares, which leans
against any other yield. Counts cover the hours of the same UTC day that could
still use the report.
"""

import json

import numpy as np

import places as pl
import regional as rg
import run
import tally
from places import OUT, ev  # isort: skip

KINDS = ("ridge", "makoto")


def table(y, mode):
    q, x = tally.base(y, mode), pl.load(y, mode)[0]
    t = q["b"][f"{mode}_trig"]
    n = len(t)
    due = np.bincount(q["k"], q["due"], minlength=n)
    full = np.exp(q["v7"]) * q["still"] + np.bincount(q["e"], q["r"], minlength=len(q["still"]))
    seen = np.bincount(q["i"], q["r"] / full[q["e"]], minlength=n)
    near = np.bincount(q["i"], minlength=n)
    m = rg.saved(y, mode)
    g = [rg.yields(m, x, k)[1] for k in KINDS]
    return np.column_stack((t[:, :5], due, seen, near, *g, x))


def fifths(a, column):
    """Five groups of equal expected count, from the lowest yield to the highest."""
    a = a[np.argsort(a[:, column], kind="stable")]
    part = np.minimum((np.cumsum(a[:, 5]) / a[:, 5].sum() * 5).astype(int), 4)
    out = []
    for k in range(5):
        r = a[part == k]
        out.append(dict(reports=len(r), one_law=r[:, 5].sum(), regional=(r[:, 5] * np.exp(r[:, column])).sum(), attributed=r[:, 6].sum()))
    return [{k: round(float(v), 1) for k, v in r.items()} for r in out]


if __name__ == "__main__":
    run.verify()
    out = {}
    for mode in ev.MODES:
        a = np.vstack([table(y, mode) for y in (*tally.REPLAY, 2026)])
        out[mode] = dict(fifths={k: fifths(a, 8 + i) for i, k in enumerate(KINDS)})
        shallow = a[a[:, 3] < 70]
        out[mode]["fifths_shallower_than_70_km"] = {k: fifths(shallow, 8 + i) for i, k in enumerate(KINDS)}
        big = a[a[:, 4] >= 7.5]
        out[mode]["M7.5 and above"] = [
            dict(
                date=str(np.datetime64(int(r[0]), "D")),
                latitude=round(r[1], 1),
                longitude=round(r[2], 1),
                depth=round(r[3]),
                magnitude=round(r[4], 1),
                one_law=round(r[5], 1),
                ridge=round(r[5] * np.exp(r[8]), 1),
                makoto=round(r[5] * np.exp(r[9]), 1),
                attributed=round(r[6], 1),
                nearby=int(r[7]),
            )
            for r in big
        ]
        for name in ("fifths", "fifths_shallower_than_70_km"):
            for k, rows in out[mode][name].items():
                print(mode, name, k)
                for r in rows:
                    print("   ", r, "law x", round(r["attributed"] / r["one_law"], 2), "regional x", round(r["attributed"] / r["regional"], 2))
    out["weights"] = {m: {str(y): {k: round(float(v), 3) for k, v in rg.describe(rg.saved(y, m), "ridge").items()} for y in (*tally.REPLAY, 2026)} for m in ev.MODES}
    run.write(OUT / "look.json", json.loads(json.dumps(out, default=float)))
    print(json.dumps(out["weights"]["prompt"]["2026"]))
    for r in sorted(out["prompt"]["M7.5 and above"], key=lambda r: -r["one_law"])[:24]:
        print(r)
