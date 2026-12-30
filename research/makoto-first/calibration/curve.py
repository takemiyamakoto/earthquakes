"""One scoring step on prior blocks, a shape constraint and grouped checks."""

import hashlib
import json
from pathlib import Path
import numpy as np

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
OLD = ROOT / "research/makoto-horizons"
SCRATCH = ROOT / ".cache/makoto-first/v1/calibration"
GRID = 130392
NAMES = ("Soon", "ridge", "cart", "makoto")
MODES = ("revised", "delayed")
STARTS = dict(
    dev=(2008, 2010, 2012), replay=tuple(range(2014, 2026, 2)), extension=(2026,)
)
KNOTS = np.array([-20, -16, -12, -9, -6, -4, -2, 0, 2, 4, 6.0])
EDGES = np.array([1e-6, 1e-5, 1e-4, 0.001, 0.01, 0.05, 0.1, 0.25, 0.5])
M = len(KNOTS)
F = 8 + 13 * 10


def check(ok, message):
    if not ok:
        raise ValueError(message)


def save(name, record):
    p = HERE / name
    data = (json.dumps(record, allow_nan=False, separators=(",", ":")) + "\n").encode()
    if p.exists():
        check(p.read_bytes() == data, f"different {name}")
    else:
        with p.open("xb") as f:
            f.write(data)


def read(name):
    return json.loads((HERE / name).read_bytes())


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def solve(stats):
    rhs, diag, off = np.moveaxis(stats, -1, 0)
    d = np.diff(np.eye(M), axis=0)
    a = np.diag(diag + 18) + 44 * d.T @ d + np.diag(off[:-1], 1) + np.diag(off[:-1], -1)
    coef = np.linalg.solve(a, rhs).clip(-0.8, 0.8)
    for j, step in enumerate(np.diff(KNOTS) * np.log(2)):
        coef[j + 1] = max(coef[j + 1], coef[j] - 0.19 * step)
    return coef


def fit(history, y):
    check(tuple(history) == tuple(range(2008, y, 2)), "incomplete or later fit block")
    total = np.zeros((2, 4, M, 3))
    for t, stats in history.items():
        check(
            t + 2 <= y and stats.shape == total.shape and np.isfinite(stats).all(),
            "training block",
        )
        total += stats
    return np.array([[solve(m) for m in mode] for mode in total])


def reference(soon, m, params, ratios, n, coef, span):
    """Independent NumPy implementation for one complete issue."""
    q, a, k = params
    prior = q * m if span == 30 else np.log1p(k * a * m) / k
    p = -np.expm1(-prior)
    out = []
    mom = []
    z = (n > 0).astype(float)
    for j in range(4):
        if j:
            r = ratios[:, j - 1]
            chance = p * ((1 - p) * r + p)
            rate = chance + (m - p) * ratios[:, j + 2]
            haz = prior - np.log((1 - p) + (2 - r) * p)
        else:
            rate = soon
            haz = q * rate
            chance = -np.expm1(-haz)
        b = haz / (1 + haz)
        basis = np.array([np.interp(np.log2(haz), KNOTS, v) for v in np.eye(M)])
        w = b * (1 - b)
        fisher = (basis * w) @ basis.T
        mom.append(
            np.column_stack(
                [basis @ (z - b), np.diag(fisher), np.r_[np.diag(fisher, 1), 0.0]]
            )
        )
        pred = b + w * (coef[j] @ basis)
        c = np.minimum(pred, rate)
        result = [rate.sum()]
        for v in (chance, c, b):
            no = -haz if v is chance else np.log1p(-v)
            result += [np.sum((v - z) ** 2), np.where(z, np.log(v), no).sum()]
        result.append(int((pred > rate).sum()))
        dlog = np.where(z, np.log(c / chance), np.log1p(-c) + haz)
        ds = (chance - z) ** 2 - (c - z) ** 2
        grouped = []
        for v, fields in (
            (chance, [None, chance, z, c, b, ds, dlog]),
            (c, [None, c, z]),
            (b, [None, b, z]),
        ):
            bins = np.searchsorted(EDGES, v, side="right")
            grouped.extend(np.bincount(bins, weights=f, minlength=10) for f in fields)
        out.append(np.r_[result, np.array(grouped).T.ravel()])
    return np.array(out), np.array(mom)
