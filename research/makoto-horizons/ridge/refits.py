"""Train reduced ridge models, matching the original geometry, blocks and objective."""

import ctypes
import subprocess
from functools import cache
from concurrent.futures import ProcessPoolExecutor
import os
import time
import numpy as np

from attribution import (
    ar,
    model,
    HERE,
    ROOT,
    YEARS,
    GROUPS,
    prepare,
    info,
    log_rate,
    resample,
)

CACHE = ROOT / ".cache/makoto-horizons/v1/ridge"
TILE = 512
DROP = {
    "dynamic": {
        "full": [],
        "intercept": list(range(28)),
        "noForecast": GROUPS["dynamic"]["forecast"],
        "noReports": list(range(2, 16)),
        "noEngineered": list(range(6, 16)),
        "noSpatial": GROUPS["dynamic"]["spatial"],
        "noOutlook": [21],
    },
    "fixed": {
        "full": [],
        "intercept": list(range(16)),
        "noErrors": [14, 15],
    },
}
DESIGNS = {
    "full": ("full", "full"),
    "intercept": ("intercept", "intercept"),
    "noForecast": ("noForecast", "full"),
    "noReports": ("noReports", "full"),
    "noEngineered": ("noEngineered", "full"),
    "noSpatial": ("noSpatial", "intercept"),
    "noErrors": ("full", "noErrors"),
    "noOutlook": ("noOutlook", "full"),
}


def compile_kernel():
    CACHE.mkdir(parents=True, exist_ok=True)
    subprocess.run(
        [
            "clang++",
            "-O3",
            "-std=c++17",
            "-Wall",
            "-Wextra",
            "-Werror",
            "-fPIC",
            "-shared",
            str(HERE / "gradient.cc"),
            "-o",
            str(CACHE / f"sweep-{os.getpid()}.so"),
        ],
        check=True,
    )
    os.environ["RIDGE_KERNEL"] = str(CACHE / f"sweep-{os.getpid()}.so")


@cache
def kernel():
    handle = ctypes.CDLL(os.environ["RIDGE_KERNEL"]).sweep
    handle.restype = ctypes.c_double
    handle.argtypes = [ctypes.c_void_p, ctypes.c_int, ctypes.c_int] + [
        ctypes.c_void_p
    ] * 5
    return handle


def step(z, mu, n, beta, active):
    p = len(beta)
    assert 1 <= p <= 29 and 0 < len(mu) < 2**31
    assert z.shape == ((len(mu) + TILE - 1) // TILE, p, TILE) and z.dtype == np.int16
    assert beta.shape == active.shape == (p,) and active.dtype == np.int32
    assert (
        mu.shape == n.shape == (len(mu),)
        and mu.dtype == n.dtype == beta.dtype == np.float64
    )
    assert all(x.flags.c_contiguous for x in (z, mu, n, beta, active))
    gradient = np.empty_like(beta)
    obj = kernel()(
        z.ctypes.data,
        p,
        len(mu),
        *[x.ctypes.data for x in (mu, n, beta, active, gradient)],
    )
    assert np.isfinite(obj)
    return obj, gradient


def matrix(raw, mu, n, m, scale):
    p = raw.shape[1] + 1
    z = np.zeros(((len(n) + TILE - 1) // TILE, p, TILE), np.int16)
    gram = np.zeros((p, p))
    moments = np.zeros(p)
    for sl in model.chunks(len(n)):
        k = sl.start // TILE
        q = model.standardized(raw[sl].astype(float) / scale, m)
        x = model.design(q)
        gram += x.T @ (mu[sl, None] * x)
        moments += n[sl] @ x
        if len(q) % TILE:
            q = np.pad(q, ((0, TILE - len(q) % TILE), (0, 0)))
        z[k : k + len(q) // TILE, 1:, :] = q.reshape(-1, TILE, p - 1).transpose(0, 2, 1)
    z[:, 0, :] = 32
    return z, gram, moments


def fit(z, mu, n, gram, moments, drop):
    p = len(moments)
    active = np.ones(p, np.int32)
    active[[i + 1 for i in drop]] = 0
    ids = np.flatnonzero(active)
    penalty = np.full(p, 120.0)
    penalty[0] = 50
    pre = np.zeros_like(gram)
    sub = np.ix_(ids, ids)
    pre[sub] = np.linalg.inv(gram[sub] + np.diag(penalty[ids]))
    best = np.zeros(p)
    trace = [0.0]
    beta = pre @ (moments - gram[:, 0])
    for j in range(1, 14):
        if len(ids) == 1:
            d = beta[0].clip(-0.8, 0.8)
            obj = d * moments[0] - np.expm1(d) * gram[0, 0]
            g = np.zeros(p)
            if abs(beta[0]) <= 0.8:
                g[0] = moments[0] - np.exp(d) * gram[0, 0]
        else:
            obj, g = step(z, mu, n, beta, active)
        value = float(obj - 0.5 * (penalty * beta) @ beta)
        if value < trace[-1]:
            beta = (best + beta) / 2
            continue
        trace.append(value)
        best = beta
        if trace[-1] - trace[-2] < 1e-6:
            break
        beta = beta + pre @ (g - penalty * beta)
    assert np.all(best[active == 0] == 0.0)
    return best, trace


def refit(h, y, part):
    t = time.monotonic()
    m = info(h, y, part)
    raw, mu, n = model.training(h, y, part)
    assert len(raw) == m["rows"] and abs(mu.sum() - m["expected"]) < 1e-7
    assert n.sum() == m["observed"] and m["lastBlock"] == y - 2
    z, gram, moments = matrix(raw, mu, n, m, 32 if part == "dynamic" else 1)
    del raw
    record = {}
    for name, drop in DROP[part].items():
        beta, trace = fit(z, mu, n, gram, moments, drop)
        record[name] = dict(beta=beta.tolist(), objective=trace)
        if name == "full":
            err = float(np.max(abs(beta - m["beta"])))
            record[name]["maxError"] = err
            assert err < 1e-7, (
                h,
                y,
                part,
                err,
                beta.tolist(),
                m["beta"],
                trace,
                m["trace"],
            )
        if part == "dynamic":
            print(h, y, name, round(time.monotonic() - t, 1), flush=True)
    del z, mu, n
    coefficients = np.array([v["beta"] for v in record.values()]).T
    refs = ar.read(ar.OUT / f"gains/{h}-{y}.json")
    for s, key in enumerate(ar.SCENARIOS):
        x, mu, n = model.samples(h, y, part, s)
        scores = np.zeros(len(record))
        for ix in model.chunks(len(x)):
            delta = log_rate(model.design(model.standardized(x[ix], m)) @ coefficients)
            scores += n[ix] @ delta - mu[ix] @ np.expm1(delta)
        for k, value in zip(record, scores, strict=True):
            record[k][key] = float(value)
        assert abs(scores[0] - refs[key][part]["ridge"]) < 1e-6, (part, key)
    return record


def one(args):
    h, y = args
    path = HERE / "fits" / f"{h}-{y}.json"
    if not path.exists() or os.environ.get("REFIT_RIDGE"):
        results = dict(year=y, h=h, n=sum(d["n"] for d in ar.ledger(h, y)))
        for part in GROUPS:
            results[part] = refit(h, y, part)
        ar.save(path, results)
    print("ok", h, y, flush=True)


def report():
    result = {}
    for phase, years in (("replay", YEARS[:-1]), ("extension", YEARS[-1:])):
        result[phase] = {}
        for h in ar.HORIZONS:
            data = [ar.read(HERE / f"fits/{h}-{y}.json") for y in years]
            n = [row["n"] for row in data]
            models = result[phase][str(h)] = {}
            for scenario in ar.SCENARIOS:
                by = models[scenario] = {}
                values = {
                    name: np.array(
                        [
                            row["dynamic"][d][scenario] + row["fixed"][f][scenario]
                            for row in data
                        ]
                    )
                    for name, (d, f) in DESIGNS.items()
                }
                for name, v in values.items():
                    by[name] = dict(
                        vsSoon=resample(v, n), fullMinus=resample(values["full"] - v, n)
                    )
    ar.save(HERE / "refits.json", result)


if __name__ == "__main__":
    prepare()
    assert (
        ar.digest(HERE / "OUTLOOK.md")
        == (HERE / "OUTLOOK.sha256").read_text().split()[0]
    )
    compile_kernel()
    jobs = [
        (30, 2014),
        (1, 2014),
        (7, 2014),
        *((h, y) for y in YEARS[1:] for h in (1, 7, 30)),
    ]
    with ProcessPoolExecutor(2) as pool:
        list(pool.map(one, jobs))
    report()
