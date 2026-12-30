"""Full census of out-of-fold forecasts, including all empty cells."""

import ctypes
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor
from functools import cache
from itertools import islice
from time import monotonic

import numpy as np

from common import (
    CACHE,
    HERE,
    N,
    DAYS,
    a,
    read,
    old,
    factor,
    pack,
    years,
    parallel,
    LOCK,
)
from learn import ratios, APPROACHES

NAMES = ("Soon", "priorRidge", "priorCart", "priorMix", "anchor", *APPROACHES)
K = len(NAMES)
REGION = np.ascontiguousarray(a.regions(), np.int32)
SECTOR = ((a.LONG + 180) / 90).astype(np.int32)
NR = int(REGION.max()) + 1
F = 38


def build():
    subprocess.run(
        [
            "clang++",
            "-std=c++17",
            "-O3",
            "-Wall",
            "-Werror",
            "-shared",
            "-fPIC",
            str(HERE / "census.cc"),
            "-o",
            str(CACHE / "census.so"),
        ],
        check=True,
    )


@cache
def native():
    op = ctypes.CDLL(str(CACHE / "census.so")).evaluate
    op.argtypes = [ctypes.c_void_p] * 7 + [ctypes.c_int] * 2 + [ctypes.c_void_p] * 3
    op.restype = ctypes.c_int
    return op


def score(h, m, n, p, r, t, out, reg, sec):
    checks = [
        (m, (N,), np.float64),
        (n, (N,), np.int16),
        (p, (N, 4), np.float64),
        (r, (N, 9), np.float64),
        (t, (7,), np.float64),
        (REGION, (N,), np.int32),
        (SECTOR, (N,), np.int32),
        (out, (K, F), np.float64),
        (reg, (NR, K + 1), np.float64),
        (sec, (4, K + 1), np.float64),
    ]
    args = []
    for j, (v, shape, dtype) in enumerate(checks):
        if (
            v.dtype != dtype
            or v.shape != shape
            or not v.flags.c_contiguous
            or (j > 6 and not v.flags.writeable)
        ):
            raise ValueError((j, v.shape, v.dtype, v.flags))
        args.append(v.ctypes.data)
    rc = native()(*args[:7], NR, h, *args[7:])
    if rc:
        raise ValueError(("native census", rc))


def params(h, y):
    period = "dev" if y < 2014 else "replay" if y < 2026 else "extension"
    record = read(a.OUT / f"{period}.json")
    return np.asarray(
        [
            [d["q"], *np.ravel(d["parameters"])]
            for s in a.SCENARIOS
            for d in [record[s][str(h)]["curves"][str(y)]]
        ]
    )


def path(h, y):
    return CACHE / f"replay-{h}-{y}.npz"


def go(key):
    h, y = key
    if y >= 2014 and not LOCK.exists():
        raise ValueError("Choice missing")
    start = monotonic()
    coef = ratios(y)
    if not np.all((coef > 0.62) & (coef < 1.61)):
        raise ValueError("coefficient")
    sources = [old(h, y, s, True) for s in range(2)]
    param = params(h, y)
    days = a.ledger(h, y)
    t = np.asarray([d["t"] for d in days])
    quarters, qcode = np.unique((t / 91.3125).astype(int), return_inverse=True)
    areas = np.zeros((2, len(quarters), NR, K + 1))
    sectors = np.zeros((2, 4, K + 1))
    daily = np.zeros((2, len(t), K, F))
    labels = np.zeros((len(t), 4))
    native()

    def batch(offset, chunk):
        local = np.zeros_like(areas)
        sec = np.zeros_like(sectors)
        for j, (d, m, _) in enumerate(chunk, offset):
            assert d == days[j]
            n = a.actual(d)
            z = n > 0
            labels[j] = [n.sum(), z.sum(), m.sum(), n[z] @ np.log(m[z]) - m.sum()]
            for s in range(2):
                p = factor(sources[s], d["t"])
                score(
                    h, m, n, p, coef, param[s], daily[s, j], local[s, qcode[j]], sec[s]
                )
        return local, sec

    threads = 3 if h == 1 else 2
    source = a.grids(h, y, False)
    with ThreadPoolExecutor(threads) as pool:
        jobs = []
        for j in range(0, len(t), 24):
            jobs.append(pool.submit(batch, j, list(islice(source, 24))))
            while jobs and (len(jobs) > threads or j + 24 >= len(t)):
                g, u = jobs.pop(0).result()
                areas += g
                sectors += u
    np.testing.assert_array_equal(daily[0, :, 0], daily[1, :, 0])
    assert np.all(daily[:, :, :, 8::3].sum(axis=-1) == N)
    assert np.all(daily[:, :, :, 10::3].sum(axis=-1) == labels[:, 1, None])
    np.testing.assert_allclose(
        daily[:, :, :, 1],
        daily[:, :, :, 2] + daily[:, :, :, 3] + labels[:, 2, None] - daily[:, :, :, 0],
        atol=1e-7,
        rtol=0,
    )
    np.testing.assert_allclose(
        areas.sum((1, 2))[:, 1:], daily[:, :, :, 1].sum(1), atol=1e-7, rtol=0
    )
    np.testing.assert_allclose(
        sectors.sum(1)[:, 1:], daily[:, :, :, 1].sum(1), atol=1e-7, rtol=0
    )
    with np.load(a.C / f"scores-{h}-{y}.npz") as base:
        np.testing.assert_allclose(
            base["gains"][:, :, :3], daily[:, :, 1:4, 1], atol=1e-7, rtol=0
        )
        np.testing.assert_allclose(
            base["probs"][:, :, :4, :2], daily[:, :, :4, 4:6], atol=1e-7, rtol=0
        )
    pack(
        path(h, y),
        t=t,
        daily=daily,
        labels=labels,
        areas=areas,
        sectors=sectors,
        quarters=quarters,
    )
    print(
        "checked",
        h,
        y,
        int(labels[:, 0].sum()),
        round(monotonic() - start, 1),
        flush=True,
    )


if __name__ == "__main__":
    phase = sys.argv[1]
    seq = years(phase)
    build()
    parallel(go, [(h, y) for h in DAYS for y in seq], 4)
