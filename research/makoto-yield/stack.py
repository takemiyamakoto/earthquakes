"""The eighth study's corrections, refitted by its own code on the new yields.

    stack.py rows YEAR MODE KIND | score YEAR MODE KIND
"""

import json
import sys
from types import SimpleNamespace

import numpy as np

import places as pl
import regional as rg
import tally
from places import OUT, TMP, ev  # isort: skip
import learners as le  # noqa: E402
import physics as ph  # noqa: E402
import rows  # noqa: E402
import score as eighth  # noqa: E402


# The corrections fitted on top of each kind of yields.
WITH = dict(ridge=("ridge", "makoto"), cart=("cart",), makoto=("makoto",))


def moved(y, mode, kind):
    """Level and log yields. The kind "law" leaves the single law alone."""
    x, _ = pl.load(y, mode)
    if kind == "law":
        return 0.0, np.zeros(len(x))
    return rg.yields(rg.saved(y, mode), x, kind)


def path(kind):
    return lambda y, mode: TMP / f"rows/{kind}-{mode}-{y}.npz"


def use(kind):
    """Point the archived row code at the new yields and at this study's files."""

    def model(y, mode):
        level, g = moved(y, mode, kind)
        fit = json.loads(json.dumps(ph.model(y, mode)))
        fit["v"][7] += level
        fake.up = np.exp(g)
        return fit

    def yields(mag, v):
        assert len(mag) == len(fake.up)
        return ph.yields(mag, v) * fake.up

    keep = dict(omori=ph.omori, scale2=ph.scale2, shares=ph.shares, FIRST_FIT=ph.FIRST_FIT)
    fake = SimpleNamespace(model=model, yields=yields, **keep)
    rows.ph, rows.path = fake, path(kind)


def corrected(y, mode, kind):
    """Gains and extra counts of the yields under each correction in WITH."""
    use(kind)
    q, r = tally.base(y, mode), rows.load(y, mode)
    m = le.train(y, mode)
    file = OUT / f"stacks/{kind}-{mode}-{y}.json"
    file.parent.mkdir(parents=True, exist_ok=True)
    file.write_text(json.dumps(m) + "\n")
    move = np.vstack([le.moves(m, x) for x in np.array_split(r["x"].astype(float), 24)])
    b = q["b"]
    gain, extra = tally.score(q, *moved(y, mode, kind))
    spot = b["spots"][b["event"]]
    at = eighth.match(r, spot // ev.N, spot % ev.N, b["e_hour"])
    np.testing.assert_allclose((q["still"] * np.exp(gain))[at >= 0], r["rate"][at[at >= 0]], rtol=1e-6)
    assert np.count_nonzero(at >= 0) == r["n"].sum()
    place = (r["day"] - b["days"][0]) * ev.NR + ev.REGION[r["cell"]]
    gains, extras = [], []
    for name in WITH[kind]:
        up = le.factor(move[:, le.KINDS.index(name)], 1.0)
        more = np.bincount(place, r["rate"] * (up - 1), minlength=extra.size)
        gains.append(gain + np.where(at >= 0, np.log(up[at]), 0))
        extras.append(extra + more.reshape(extra.shape))
    return b, gains, extras


if __name__ == "__main__":
    job, y, mode, kind = sys.argv[1], int(sys.argv[2]), *sys.argv[3:5]
    if y >= 2014:
        import run

        run.verify()
    if job == "rows":
        use(kind)
        path(kind)(y, mode).parent.mkdir(parents=True, exist_ok=True)
        rows.build(y, mode)
    else:
        b, gains, extras = corrected(y, mode, kind)
        ev.write(TMP / f"stack-{kind}-{mode}-{y}.npz", **tally.pack(b, gains, extras))
        got = {k: round(float(g.sum() - e.sum()) / len(g), 5) for k, g, e in zip(WITH[kind], gains, extras)}
        print("stacked on", kind, y, mode, got, flush=True)
