"""Paired census with all upstream controls retained from their immutable tapes."""

from time import monotonic
import ctypes
from functools import cache
import subprocess
import sys
import numpy as np
from observations import (
    CACHE,
    HERE,
    DAYS,
    N,
    a,
    c,
    past,
    grids,
    pack,
    pool,
    years,
)
from fit import tables

ORIGINAL = (
    "Soon",
    "priorRidge",
    "priorCart",
    "priorMix",
    "priorAnchor",
    "oldRidge",
    "oldCart",
    "oldMakoto",
)
NEW = (
    "blend",
    "halfRidge",
    "halfCart",
    "halfMakoto",
    "fullRidge",
    "fullCart",
    "fullMakoto",
    "halfShared",
    "fullShared",
)
CONVERSIONS = ("MarkRidge", "MarkCart", "OldP", "Poisson")
NAMES = (
    ORIGINAL + NEW + tuple(level + k for level in ("half", "full") for k in CONVERSIONS)
)
K, F = len(NAMES), 38
J = len(NEW)
REGION, SECTOR = past.REGION, past.SECTOR


def path(h, y):
    return CACHE / f"scores-{h}-{y}.npz"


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
            HERE / "census.cc",
            "-o",
            CACHE / "census.so",
        ],
        check=True,
    )


@cache
def native():
    f = ctypes.CDLL(str(CACHE / "census.so")).score
    f.argtypes = (
        [ctypes.c_void_p] * 11 + [ctypes.c_double, ctypes.c_int] + [ctypes.c_void_p] * 3
    )
    f.restype = ctypes.c_int
    return f


def score(soon, anchor, rel, report, profile, y, eff, q, oldp, scale, out, areas, quad):
    args = [
        soon,
        anchor,
        rel,
        report,
        profile,
        y,
        eff,
        q,
        REGION,
        SECTOR,
        oldp,
        out,
        areas,
        quad,
    ]
    shapes = [(N,)] * 6 + [
        (N, 7),
        (26460, 3),
        (N,),
        (N,),
        (N,),
        (17, F),
        (past.NR, J),
        (4, J),
    ]
    for i, (v, shape) in enumerate(zip(args, shapes, strict=True)):
        dtype = np.int32 if i in (3, 4, 8, 9) else np.int16 if i == 5 else np.float64
        if (
            v.shape != shape
            or v.dtype != dtype
            or not v.flags.c_contiguous
            or (i >= 11 and not v.flags.writeable)
        ):
            raise ValueError((i, shape, v.shape, v.dtype, v.flags))
    ptr = [v.ctypes.data for v in args]
    result = native()(*ptr[:11], float(scale), past.NR, *ptr[11:])
    if result:
        raise ValueError(("census", result))


def run(key):
    start = monotonic()
    h, y = key
    eff, mark = tables(y, h)
    assert (mark > 0).all() and (mark < 1).all()
    theta = c.curves(h, y)
    with np.load(past.path(h, y)) as old:
        t, labels, quarters = [old[k] for k in ("t", "labels", "quarters")]
        daily = np.zeros((2, len(t), K, F))
        daily[:, :, :8] = old["daily"][:, :, :8]
        areas = np.zeros((2, len(quarters), past.NR, 1 + 8 + J))
        sectors = np.zeros((2, 4, 1 + 8 + J))
        areas[:, :, :, :9] = old["areas"][:, :, :, :9]
        sectors[:, :, :9] = old["sectors"][:, :, :9]
    region = np.zeros((2, len(quarters), past.NR, J))
    sec = np.zeros((2, 4, J))
    for j, row in enumerate(grids(h, y)):
        s, d, soon, factors, ratio, anchor, _, rel, report, profile = row
        i = j // 2
        assert d["t"] == t[i] and s == j % 2
        n = a.actual(d)
        base = soon * factors[:, 3]
        p = c.p0(h, base, theta[s])
        oldp = p + p * (1 - p) * (ratio[:, 2] - 1)
        q = quarters.searchsorted(int(t[i] / 91.3125))
        score(
            soon,
            anchor,
            rel,
            report,
            profile,
            n,
            eff,
            mark,
            oldp,
            theta[s, 0],
            daily[s, i, 8:],
            region[s, q],
            sec[s],
        )
        if i % 80 == 0:
            oldm = oldp + (base - p) * ratio[:, 5]
            np.testing.assert_allclose(
                [oldm.sum(), oldp.sum(), np.sum((oldp - (n > 0)) ** 2)],
                [daily[s, i, 7, 0], daily[s, i, 7, 9::3].sum(), daily[s, i, 7, 4]],
                atol=1e-8,
                rtol=0,
            )
    areas[:, :, :, 9:] = region
    sectors[:, :, 9:] = sec
    for off, j in ((17, 11), (21, 14)):
        daily[:, :, off : off + 4, :4] = daily[:, :, j : j + 1, :4]
        daily[:, :, off : off + 4, 6:8] = daily[:, :, j : j + 1, 6:8]
    assert np.isfinite(daily).all() and np.all(daily[:, :, :, 8::3].sum(-1) == N)
    assert np.all(daily[:, :, :, 10::3].sum(-1) == labels[:, 1, None])
    np.testing.assert_allclose(
        daily[:, :, :, 1],
        daily[:, :, :, 2] + daily[:, :, :, 3] + labels[:, 2, None] - daily[:, :, :, 0],
        atol=1e-7,
        rtol=0,
    )
    for z in (areas.sum((1, 2)), sectors.sum(1)):
        np.testing.assert_allclose(
            z[:, 1:], daily[:, :, :17, 1].sum(1), atol=1e-7, rtol=0
        )
    pack(
        path(h, y),
        t=t,
        labels=labels,
        quarters=quarters,
        daily=daily,
        areas=areas,
        sectors=sectors,
    )
    print("scores", h, y, round(monotonic() - start, 1), flush=True)


if __name__ == "__main__":
    phase = sys.argv[1]
    build()
    pool(run, [(h, y) for h in DAYS for y in years(phase)], 4)
