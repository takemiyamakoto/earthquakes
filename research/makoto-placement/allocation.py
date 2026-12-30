"""Disjoint source neighborhoods, features, training examples and archived offsets."""

import sys
import io
from time import monotonic
import numpy as np
import origins as o
from neighbors import reported, NAMES
from origins import TMP, t, N

BUDGETS = (130, 1304, 6520)
CUTS = np.array([1e-6, 1e-5, 1e-4, 0.001, 0.01, 0.05, 0.1, 0.25, 0.5])
K = len(NAMES)
ROW = np.dtype(
    [
        ("cell", "<i4"),
        ("group", "<i4"),
        ("mean", "<f8"),
        ("hazard", "<f8"),
        ("x", "i1", (K,)),
        ("n", "<i2"),
    ]
)
TOP = np.dtype([("cell", "<i4"), ("mean", "<f8"), ("n", "<i2")])


def headings(full, h, s, day, table, steady):
    z, minor = reported(table, day, s)
    if len(z) == 0:
        return np.empty(0, ROW)
    cells = z[:, 1].astype(np.int32)
    age = day - z[:, 0]
    mag = z[:, 3]
    d = z[:, 4]
    scale = 23.0 + np.minimum(70, 6.0 * 10 ** (0.45 * (mag - 5)))
    source = 10 ** (0.75 * (mag - 5)) * np.log1p(h / (age + 0.03))
    score = source / (1 + (d / scale) ** 2) ** 1.5 / scale**2
    # Equal scores prefer earlier origin then the stored source index.
    order = np.lexsort((z[:, 2], -score, cells))
    best = order[np.r_[True, np.diff(cells[order]) != 0]]
    best = best[np.argsort(z[best, 2], kind="stable")]
    owner = z[best, 2].astype(np.int32)
    i = cells[best]
    start = np.r_[0, np.flatnonzero(np.diff(owner)) + 1]
    lens = np.diff(np.r_[start, len(i)])

    def total(x):
        return np.repeat(np.add.reduceat(x, start), lens)

    all_load = np.bincount(cells, score, minlength=N)[i]
    small = np.bincount(
        minor[:, 1].astype(int),
        minor[:, 3] * np.log1p(h / (day - minor[:, 0] + 0.04)),
        minlength=N,
    )[i]
    m = full["sequence"][i]
    p = full["p"][i]
    assert np.all((p > 0) & (p <= 1) & (m > 0))
    out = np.zeros(len(i), ROW)
    out["mean"] = m
    out["hazard"] = -np.log1p(-np.minimum(p, 1 - 1e-15)) / full["two"][i]
    out["cell"] = i
    out["group"] = owner
    u = steady[i] * h
    # Fixed clipping. Fields constant across a group can enter nonlinear interactions.
    features = [
        np.full(len(i), {1: -1.5, 7: 0.0, 30: 1.5}[h]),
        mag[best] - 5,
        np.log1p(12 * age[best]) - 2.7,
        d[best] / 45 - 1.5,
        z[best, 5],
        np.log1p(d[best] / scale[best]) * 2 - 1.5,
        0.55 * np.log(u / total(u) * lens.repeat(lens)),
        0.65 * np.log(m / u),
        np.log(all_load / score[best]),
        np.log1p(4 * all_load / m),
        z[best, 6] * 3,
        np.log1p(small),
        0.65 * np.log(m / total(m) * lens.repeat(lens)),
        np.log1p(z[best, 7]) - 1.5,
    ]
    x = np.column_stack(features)
    if not np.isfinite(x).all():
        raise ValueError("Invalid inputs")
    out["x"] = np.rint(8 * x).clip(-32, 32).astype(np.int8)
    return out


def groups(r):
    return (
        np.r_[0, 1 + np.flatnonzero(np.diff(r["group"]) != 0)]
        if len(r)
        else np.array([], int)
    )


def active_training(r):
    start = groups(r)
    if not len(r):
        return r
    lens = np.diff(np.r_[start, len(r)])
    hit = np.add.reduceat(r["n"], start) > 0
    use = r[np.repeat(hit & (lens > 1), lens)]
    use["group"] = np.cumsum(np.r_[True, np.diff(use["group"]) != 0]) if len(use) else 0
    return use


def join(records):
    k = 0
    parts = []
    for piece in records:
        if len(piece) == 0:
            continue
        z = piece.copy()
        z["group"] += k
        k = int(z["group"][-1])
        parts.append(z)
    return np.concatenate(parts)


def training_path(h, y):
    return TMP / f"train-{h}-{y}.npy"


def store(h, y, parts):
    with io.BytesIO() as buf:
        np.save(buf, join(parts), allow_pickle=False)
        t.a.exact(training_path(h, y), buf.getvalue())


def table_for(y):
    with np.load(TMP / f"links-{y}.npz") as inp:
        return dict(inp)


def make_training(key):
    h, y = key
    table = table_for(y)
    steady, _ = t.o.state(t.o.previous.load(y))
    pool = []
    started = monotonic()
    for d, soon, n, scenarios in o.frames(h, y):
        for s, full in enumerate(scenarios):
            r = headings(full, h, s, d["t"], table, steady)
            r["n"] = n[r["cell"]]
            pool.append(active_training(r))
    store(h, y, pool)
    print(
        "training archive",
        h,
        y,
        len(join(pool)),
        round(monotonic() - started, 2),
        flush=True,
    )


if __name__ == "__main__":
    phase = sys.argv[1]
    if phase not in ("dev", "replay"):
        raise ValueError(phase)
    t.c.parallel(make_training, [(h, y) for h in t.DAYS for y in o.PHASES[phase]], 3)
