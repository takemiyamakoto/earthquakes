"""Paired global grid replay and past-only negative-binomial occurrence calibration."""

import ctypes
import sys
import subprocess
from concurrent.futures import ThreadPoolExecutor, ProcessPoolExecutor
from functools import cache
import numpy as np
from scipy.optimize import minimize
from archive import (
    HOME,
    OUT,
    C,
    OLD,
    N,
    LONG,
    SCENARIOS,
    PHASES,
    HORIZONS,
    DECISION,
    regions,
    table,
    dynamic,
    ledger,
    actual,
    read,
    previous,
    grids,
    exact,
)
from model import predict, select

METHODS = ("ridge", "cart", "selected", "oldRidge", "oldCart", "oldDeep")
PROBS = ("Soon", "ridge", "cart", "selected", "original")
NR = int(regions().max()) + 1
SECTOR = ((LONG + 180) / 90).astype(np.int32)
REGION = regions().astype(np.int32)
HIST = (3, 4096, 3)
PTR = ctypes.c_void_p


def compile_metrics():
    subprocess.run(
        [
            "clang++",
            "-std=c++17",
            "-O3",
            "-Wall",
            "-Werror",
            "-shared",
            "-fPIC",
            str(HOME / "metrics.cc"),
            "-o",
            str(C / "metrics.so"),
        ],
        check=True,
    )


@cache
def kernel():
    f = ctypes.CDLL(str(C / "metrics.so")).census
    f.argtypes = [PTR] * 4 + [ctypes.c_int, PTR, ctypes.c_double] + [PTR] * 7
    f.restype = ctypes.c_int
    return f


def evaluate(mu, y, factors, q, curves, area, sector, prob, hist, raw, day):
    spec = [
        (mu, (N,), np.float64),
        (y, (N,), np.int16),
        (factors, (N, 6), np.float64),
        (REGION, (N,), np.int32),
        (SECTOR, (N,), np.int32),
        (curves, (3, 2), np.float64),
        (area, (NR, 7), np.float64),
        (sector, (4, 7), np.float64),
        (prob, (5, 36), np.float64),
        (hist, HIST, np.float64),
        (raw, (22,), np.float64),
        (day, (6,), np.float64),
    ]
    pointers = []
    for j, (a, d, t) in enumerate(spec):
        if (
            a.shape != d
            or a.dtype != t
            or not a.flags.c_contiguous
            or (j >= 6 and not a.flags.writeable)
        ):
            raise ValueError((a.shape, a.dtype, d, t))
        pointers.append(a.ctypes.data)
    if kernel()(*pointers[:4], NR, pointers[4], q, *pointers[5:]):
        raise ValueError("grid validation failed")


def hazard(x, p):
    a, k = p
    return np.log1p(k * a * x) / k


def calibrate(history, y):
    assert all(b < y for b in history)
    summary = sum(
        (v * 2 ** (-(y - b - 2) / 4) for b, v in history.items()), np.zeros(HIST)
    )
    curves = []
    for data in summary:
        count, total, occ = data[data[:, 0] > 0].T
        x = total / count

        def cost(par):
            a, k = par[0], np.exp(par[1])
            h = hazard(x, [a, k])
            loss = (
                0.5 * ((a - 0.92) / 0.07) ** 2
                + 0.5 * ((par[1] - np.log(1.5)) / 0.6) ** 2
            )
            p = -np.expm1(-h)
            loss += h @ (count - occ) - occ @ np.log(p)
            dh = count - occ / p
            da = x / (1 + a * k * x)
            return loss, np.array(
                [
                    da @ dh + (a - 0.92) / 0.07**2,
                    (a * da - h) @ dh + (par[1] - np.log(1.5)) / 0.6**2,
                ]
            )

        res = minimize(
            cost,
            [0.92, np.log(1.5)],
            method="L-BFGS-B",
            jac=True,
            bounds=((0.5, 1.0), (np.log(0.05), np.log(20))),
            options={"ftol": 1e-13, "maxls": 60},
        )
        if not res.success:
            raise ValueError(res)
        curves.append([res.x[0], np.exp(res.x[1])])
    return np.array(curves)


def correction(h, y, s, selected):
    models = {k: read(OUT / f"models/{h}-{y}-{k}.json") for k in ("fixed", "dynamic")}
    older = {
        k: read(OLD / f"results/models/{h}/{y}/{k}.json")
        for k in ("background", "active")
    }
    x = table("background", h, y)["x"].astype(float)
    b = predict(models["fixed"], x)
    a = previous.predict(older["background"], x)
    now = ("ridge", "cart", selected)
    prior = ("ridge", "cart", "deep")
    base = np.exp(np.column_stack([b[k] for k in now] + [a[k] for k in prior]))
    rows = dynamic(h, y, s)
    prev = table(("active", "delayed")[s], h, y)
    use = rows["z"][:, 24] != 0
    for k in ("cell", "day"):
        assert np.array_equal(rows[k][use], prev[k])
    v = base[rows["cell"]]
    b = predict(models["dynamic"], rows["z"].astype(float) / 32)
    v[:, :3] = np.exp(np.column_stack([b[k] for k in now]))
    extra = np.empty((len(prev), 3))
    for j in range(0, len(prev), 65536):
        sl = slice(j, j + 65536)
        a = previous.predict(older["active"], prev["x"][sl])
        extra[sl] = np.exp(np.column_stack([a[k] for k in prior]))
    v[use, 3:] = extra
    return base, rows, v


def histpath(h, y):
    return C / f"hist-{h}-{y}.npy"


def blockpath(h, y):
    return C / f"scores-{h}-{y}.npz"


def replay(h, y, selected, threads):
    assert y < 2014 or DECISION.exists()
    history = {b: np.load(histpath(h, b)) for b in range(2004, y, 2)}
    prev = ledger(h, y - 2)
    q = (100 + sum(d["occupied"] for d in prev)) / (100 + sum(d["n"] for d in prev))
    curves = np.array(
        [calibrate({b: m[s] for b, m in history.items()}, y) for s in (0, 1)]
    )
    days = ledger(h, y)
    quarters = sorted({int(d["t"] / 91.3125) for d in days})
    t = np.array([d["t"] for d in days])
    times = np.array([quarters.index(int(i / 91.3125)) for i in t])
    coarse = np.zeros((2, len(quarters), NR, 7))
    sector = np.zeros((2, 4, 7))
    probs = np.zeros((2, len(days), 5, 36))
    raw = np.zeros((2, len(days), 22))
    gains = np.zeros((2, len(days), 6))
    hist = np.zeros((2, *HIST))
    setup = [correction(h, y, s, selected) for s in (0, 1)]
    kernel()

    def batch(start, chunk):
        a = np.zeros_like(coarse)
        u = np.zeros_like(sector)
        c = np.zeros_like(hist)
        for j, (d, mu, _) in enumerate(chunk, start):
            assert days[j] == d
            target = actual(d)
            for s, (bg, rates, dyn) in enumerate(setup):
                weights = bg.copy()
                left, right = rates["day"].searchsorted([d["t"], d["t"] + 1])
                idx = rates["cell"][left:right]
                assert np.array_equal(rates["n"][left:right], target[idx])
                assert np.array_equal(rates["mu"][left:right], mu[idx])
                weights[idx] = dyn[left:right]
                evaluate(
                    mu,
                    target,
                    weights,
                    q,
                    curves[s],
                    a[s, times[j]],
                    u[s],
                    probs[s, j],
                    c[s],
                    raw[s, j],
                    gains[s, j],
                )
        return a, u, c

    from itertools import islice

    with ThreadPoolExecutor(threads) as pool:
        source = grids(h, y, False)
        queue = []
        for j in range(0, len(days), 24):
            queue.append(pool.submit(batch, j, list(islice(source, 24))))
            if len(queue) >= threads + 1 or j + 24 >= len(days):
                while queue:
                    a, u, c = queue.pop(0).result()
                    coarse += a
                    sector += u
                    hist += c
                    if j + 24 < len(days):
                        break
    expected = read(OUT / f"gains/{h}-{y}.json")
    for s, r in enumerate(SCENARIOS):
        target = gains[s].sum(0)
        assert np.allclose(target, coarse[s, :, :, 1:].sum((0, 1)), atol=1e-7, rtol=0)
        assert np.allclose(target, sector[s, :, 1:].sum(0), atol=1e-7, rtol=0)
        for k, name in enumerate(("ridge", "cart", selected)):
            assert abs(target[k] - sum(p[name] for p in expected[r].values())) < 1e-7
        assert abs(coarse[s, :, :, 0].sum() - sum(d["n"] for d in days)) < 1e-8
        assert np.all(hist[s, :, :, 0].sum(1) == N * len(days))
        assert np.all(probs[s, :, :, 6::3].sum((0, 2)) == N * len(days))
        assert np.all(probs[s, :, :, 8::3].sum((0, 2)) == raw[s, :, 2].sum())
        for k in range(6):
            components = raw[s, :, 4 + 3 * k : 7 + 3 * k].sum(0)
            assert (
                abs(
                    target[k]
                    - components[1]
                    - components[2]
                    + components[0]
                    - raw[s, :, 1].sum()
                )
                < 1e-5
            )
    assert np.array_equal(probs[0, :, 0], probs[1, :, 0])
    import io

    data = io.BytesIO()
    np.save(data, hist, allow_pickle=False)
    exact(histpath(h, y), data.getvalue())
    data = io.BytesIO()
    np.savez_compressed(
        data,
        coarse=coarse,
        sector=sector,
        probs=probs,
        raw=raw,
        gains=gains,
        times=times,
        quarters=quarters,
        t=t,
        curves=curves,
        q=q,
    )
    exact(blockpath(h, y), data.getvalue())
    print("full grid", h, y, "fitted curves", curves[:, 2, :].tolist(), flush=True)


def run(phase, h, selected):
    for y in PHASES[phase]:
        replay(h, y, selected, 4 if h == 1 else 2)


if __name__ == "__main__":
    phase = sys.argv[1]
    if phase != "dev":
        subprocess.run([sys.executable, HOME / "study.py", "check"], check=True)
    compile_metrics()
    selected = select()["chosen"]
    with ProcessPoolExecutor(3) as pool:
        jobs = [pool.submit(run, phase, h, selected) for h in HORIZONS]
        for job in jobs:
            job.result()
