"""Compiled replay with an alternative decoder and comparison against NumPy scores."""

from concurrent.futures import ProcessPoolExecutor
import ctypes as ct
import ctypes.util
from functools import cache
from pathlib import Path
import shutil
import subprocess
import sys
import numpy as np

import fields as f
import learn as l
import run

PTR = ct.c_void_p
SO = f.CACHE / "allocation.so"


def compile_native():
    subprocess.run(
        [
            "clang++",
            "-O3",
            "-std=c++17",
            "-ffp-contract=off",
            "-shared",
            "-fPIC",
            "-Wall",
            "-Werror",
            f.HERE / "allocation.cc",
            "-o",
            SO,
        ],
        check=True,
    )


@cache
def decoder():
    name = ctypes.util.find_library("zstd")
    if not name:
        name = Path(shutil.which("zstd")).resolve().parents[1] / "lib/libzstd.dylib"
    fn = ct.CDLL(str(name)).ZSTD_decompress
    fn.restype = ct.c_size_t
    fn.argtypes = [PTR, ct.c_size_t, ct.c_char_p, ct.c_size_t]
    return fn


def source(h, y, full):
    if full:
        raise ValueError("Only Soon grids needed")
    days = f.data.ledger(h, y)
    for j in range(0, len(days), 24):
        rows = days[j : j + 24]
        raw = np.empty((5, f.data.N, len(rows)), dtype="<u4")
        payload = (f.data.SHOWCASE / f"world-{h}-{y}-{j:03d}.zst").read_bytes()
        if decoder()(raw.ctypes.data, raw.nbytes, payload, len(payload)) != raw.nbytes:
            raise ValueError("Invalid decompressed length")
        np.bitwise_xor.accumulate(raw[4], axis=1, out=raw[4], dtype="<u4")
        for k, d in enumerate(rows):
            values = raw[4, :, k].view("<f4").astype(float)
            if abs(values.sum() - d["due"][1]) >= 1e-9 or not np.all(values > 0):
                raise ValueError("Frame discrepancy")
            yield d, values * d["level"][1], []


@cache
def native():
    fn = ct.CDLL(str(SO)).evaluate
    fn.argtypes = [ct.c_int, ct.c_int] + [PTR] * 12
    fn.restype = ct.c_int
    return fn


def evaluate(z, m, n, beta, grid, cells, q, hist, area, daily, check, reg=f.REGIONS):
    p = len(m)
    regions = area.shape[1]
    bound = f.STEP * 4
    assert np.all((0 <= cells) & (cells < p)) and np.all(cells[1:] > cells[:-1])
    assert z.min() >= -bound and z.max() <= bound
    if len(q):
        assert q.min() >= -bound and q.max() <= bound
    changed = np.full(p, -1, dtype=np.int32)
    changed[cells] = np.arange(len(cells))
    layout = [
        (reg, (p,), np.int64),
        (z, (p, f.DIM), np.int16),
        (m, (p,), float),
        (n, (p,), np.int16),
        (beta, (2, 11), float),
        (grid, (2, 5, 129 * 129, 2), float),
        (changed, (p,), np.int32),
        (q, (len(cells), f.DIM), np.int16),
        (hist, f.HIST, float),
        (area, (2, regions, 8), float),
        (daily, (2, 8), float),
        (check, (2,), float),
    ]
    for i, (a, shape, dtype) in enumerate(layout):
        if (
            a.dtype != dtype
            or a.shape != shape
            or not a.flags.c_contiguous
            or (i >= 8 and not a.flags.writeable)
        ):
            raise ValueError(i)
    if (
        native()(p, regions, *(a.ctypes.data for a, _, _ in layout)) != 0
        or check.max() > 1e-8
    ):
        raise ArithmeticError("Allocation failed")


def score(h, year, model, verify=False):
    beta, grid = map(np.stack, zip(*l.daily(model), strict=True))
    ledger = f.data.ledger(h, year)
    times = np.asarray([d["t"] for d in ledger])
    n = np.asarray([d["n"] for d in ledger])
    quarters, tix = np.unique((times / 91.3125).astype(int), return_inverse=True)
    stat = np.zeros((2, len(quarters), f.NREG, 8))
    daily = np.zeros((2, len(times), 8))
    check = np.zeros(2)
    hist = np.zeros(f.HIST)
    total = 0.0
    for i, (d, m, z, cells, q) in enumerate(f.samples(h, year, source)):
        obs = f.data.actual(d)
        assert d == ledger[i] and n[i] == obs.sum()
        area = np.zeros((2, f.NREG, 8))
        gains = np.zeros((2, 8))
        evaluate(z, m, obs, beta, grid, cells, q, hist, area, gains, check)
        stat[:, tix[i]] += area
        daily[:, i] = gains
        total += m.sum()
    assert i + 1 == len(ledger)
    np.testing.assert_allclose(hist[:, :, 0].sum(1), total / 2, rtol=0, atol=1e-7)
    np.testing.assert_allclose(hist[:, :, 1].sum(1), n.sum() / 2, rtol=0, atol=1e-7)
    np.testing.assert_allclose(daily.sum(1), stat.sum((1, 2)), rtol=0, atol=1e-7)
    if verify:
        with np.load(run.path(h, year)) as a, np.load(f.getpath(h, year)) as moments:
            np.testing.assert_array_equal(hist, moments["hist"])
            errors = []
            for k, val in (("gains", daily), ("coarse", stat)):
                diff = float(np.max(np.abs(a[k] - val)))
                assert diff < 1e-8
                errors.append(diff)
            print("verified", h, year, errors, flush=True)
            return dict(
                h=h, year=year, daily=errors[0], coarse=errors[1], sameMoments=True
            )
    f.save_arrays(f.getpath(h, year), hist=hist)
    f.save_arrays(
        run.path(h, year),
        t=times,
        n=n,
        quarters=quarters,
        gains=daily,
        coarse=stat,
        maxErr=check,
    )
    print(
        "native",
        h,
        year,
        np.round(daily.sum(1)[:, ::4] / n.sum(), 6).tolist(),
        flush=True,
    )


def execute(phase):
    assert phase in ("verify", "replay", "extension")
    if phase != "verify":
        import study

        study.check()
    compile_native()
    years = (2004,) if phase == "verify" else f.data.PHASES[phase]
    results = []
    with ProcessPoolExecutor(2) as pool:
        for y in years:
            model = (
                f.data.read(f.OUT / f"model-{y}.json")
                if phase == "verify"
                else l.fit(y)
            )
            jobs = [pool.submit(score, h, y, model, phase == "verify") for h in f.H]
            for job in jobs:
                results.append(job.result())
    if phase == "verify":
        f.data.save(f.OUT / "verification.json", results)


if __name__ == "__main__":
    execute(sys.argv[1])
