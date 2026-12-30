"""Read-only upstream forecasts and sufficient statistics for two different targets."""

import sys
from pathlib import Path
import io
import os
from concurrent.futures import ProcessPoolExecutor

import numpy as np

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
OUT = HERE / "results"
CACHE = ROOT / ".cache/makoto-first/v1"
OLD = ROOT / "research/makoto-horizons"
sys.path.insert(0, str(OLD))
import common as c  # noqa: E402
import learn as previous  # noqa: E402
import spatial as spatial  # noqa: E402
import replay as past  # noqa: E402,F401

a = c.a
N, DAYS, MODES = c.N, c.DAYS, c.MODES
PERIOD = dict(dev=(2010, 2012), replay=c.PERIOD["replay"], extension=(2026,))
LOCK = OUT / "choice.json"
HISTORY = (2008,)
SAVE, READ = c.save, c.read
SHAPE = (49, 12, 5, 9)
WEIGHT = 1.0 / 6


def years(phase):
    if phase != "dev":
        from seal import check

        check()
    return PERIOD[phase]


def pool(method, items, jobs=3):
    with ProcessPoolExecutor(int(os.environ.get("JOBS", jobs))) as p:
        return list(p.map(method, items))


def pack(path, **kwargs):
    f = io.BytesIO()
    np.savez(f, **kwargs)
    a.exact(path, f.getvalue())


def state(x):
    steady = np.exp(x[:, 0])
    # A coarse stable profile of the location for the mark likelihood.
    profile = np.searchsorted([0.00008, 0.0005], steady) * 3
    profile += np.searchsorted([0.12, 0.45], x[:, 12])
    return steady, profile.astype(np.int32)


def reports(rec, t):
    lo, hi = rec["day"].searchsorted([t, t + 1])
    rows = rec[lo:hi]
    # Four nested indicators in the earlier quantized feature archive.
    z = rows["z"]
    mag = 5 + z[:, 3] * 1.5 / 32
    many = z[:, 4] * 1.5 / 32 + 1.5 >= np.log(3) - 0.025
    active = z[:, 24] > 0
    flags = np.where(mag >= 6, 4, np.where(mag >= 5, 3, np.where(many, 2, 1)))
    out = np.zeros(N, dtype=np.int32)
    out[rows["cell"]] = flags * active
    return out


def mark_code(mu, relative, report, profile):
    level = np.floor(2 * np.log2(mu) + 0.5).astype(int).clip(-36, 12) + 36
    contrast = np.floor(np.log2(relative) + 0.5).astype(int).clip(-3, 8) + 3
    return ((level * 12 + contrast) * 5 + report) * 9 + profile


def mark_inputs(code, h):
    level, contrast, active, profile = np.unravel_index(code, SHAPE)
    return np.column_stack(
        (
            (level - 36) / 2,
            np.full(len(code), np.log2(h)),
            contrast - 3,
            profile // 3,
            active > 0,
            active >= 2,
            active >= 3,
            active >= 4,
            profile % 3,
        )
    ).astype(float)


def base(soon, factors, ratio, h, theta):
    m = soon * factors[:, 3]
    p = c.p0(h, m, theta)
    adjusted = p + p * (1 - p) * (ratio[:, 2] - 1)
    original = adjusted + (m - p) * ratio[:, 5]
    return original * ((soon * factors[:, 0]) / original) ** 0.4


def grids(h, y):
    if y >= 2014 and not LOCK.exists():
        raise ValueError("missing choice")
    steady, profile = state(previous.load(y))
    ratio = previous.ratios(y)
    sources = [c.old(h, y, s, True) for s in range(2)]
    params = c.curves(h, y)
    for d, soon, _ in a.grids(h, y, False):
        rel = soon / (steady * h)
        hot = rel > 3
        for s, src in enumerate(sources):
            factors = c.factor(src, d["t"])
            report = reports(src[1], d["t"])
            m = base(soon, factors, ratio, h, params[s])
            yield s, d, soon, factors, ratio, m, hot, rel, report, profile


def prepare(key):
    h, y = key
    totals = np.zeros((2, N, 2))
    marks = []
    exposure = np.zeros((2, 2))
    for s, d, soon, factors, ratio, m, hot, rel, report, profile in grids(h, y):
        n = a.actual(d)
        occupied = np.flatnonzero(n)
        ix = mark_code(m[occupied], rel[occupied], report[occupied], profile[occupied])
        marks.append(
            np.column_stack((ix, m[occupied], n[occupied], np.full(len(ix), h)))
        )
        exposure[s] += [m.sum(), n.sum()]
        totals[0, :, 0] += m
        totals[0, occupied, 1] += n[occupied]
        totals[1, hot, 0] += m[hot]
        up = occupied[hot[occupied]]
        totals[1, up, 1] += n[up]
    totals[0] -= totals[1]
    assert totals.min() >= -1.0e-12
    totals = np.maximum(totals, 0)
    rows = np.vstack(marks)
    np.testing.assert_allclose(totals.sum((0, 1)), exposure.sum(0), atol=1e-8, rtol=0)
    assert rows[:, 2].sum() == 2 * sum(d["n"] for d in a.ledger(h, y))
    pack(CACHE / f"cases-{y}-{h}.npz", totals=totals, marks=rows)
    print("exposure", y, h, len(rows), flush=True)


if __name__ == "__main__":
    phase = sys.argv[1]
    periods = (HISTORY if phase == "dev" else ()) + years(phase)
    pool(prepare, [(h, y) for y in periods for h in DAYS], 4)
