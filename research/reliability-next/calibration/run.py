"""Rolling daily occurrence study, reusing the prior release's grids and parameters."""

from pathlib import Path
from concurrent.futures import ThreadPoolExecutor
from datetime import date, timedelta
from functools import lru_cache
import argparse
import ctypes
import csv
import hashlib
import json
import os
import subprocess
import sys

# Keep numerical library threading fixed before importing NumPy.
os.environ["OMP_NUM_THREADS"] = "1"
os.environ["OPENBLAS_NUM_THREADS"] = "1"
os.environ["VECLIB_MAXIMUM_THREADS"] = "1"
os.environ["MKL_NUM_THREADS"] = "1"

import numpy as np
from scipy.optimize import minimize

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "residual"))
from independent import SHOWCASE, N, ROW, linear, nonlinear, quantize
from scenes import label

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
ARCHIVE = ROOT / "research/residual"
CACHE = ROOT / ".cache/reliability-next/calibration"
UPSTREAM = ROOT / ".cache/residual/v1"

KNOTS = np.array([0.0, 0.001, 0.01, 0.05, 0.25, 1.0, 4.0])
PRIOR = np.array([0.95, 0.85, 0.75, 0.65, 0.50, 0.30, 0.15])
EPOCH = date(1970, 1, 1)
STREAMS = ("Soon", "Deep", "delayed")
METHODS = ("reference", "geometric", "monotone", "transferred")
YEARS = tuple(range(2004, 2027, 2))


def read(path):
    return json.loads(path.read_text())


def check(ok, detail):
    if not ok:
        raise ValueError(detail)


def store(path, value):
    text = json.dumps(value, indent=2, allow_nan=False) + "\n"
    if path.exists():
        check(path.read_text() == text, f"Refusing changed output {path}")
    else:
        with path.open("x") as f:
            f.write(text)


def digest(path):
    with path.open("rb") as f:
        return hashlib.file_digest(f, "sha256").hexdigest()


def manifest():
    check(
        digest(HERE / "PLAN.md") == (HERE / "PLAN.sha256").read_text().split()[0],
        "Plan changed",
    )
    files = [
        ARCHIVE / "SHA256SUMS",
        ROOT / "data/catalog.csv",
        ROOT / "data/history.csv",
        ROOT / "data/confirm-2026.csv",
    ]
    for year in YEARS:
        for part in ("background", "active", "delayed"):
            files.append(UPSTREAM / f"{part}-1-{year}.bin")
    files.append(ARCHIVE / "inputs.json")
    # The prior release verifies all world chunks, ledgers, and model parameters.
    return {str(f.relative_to(ROOT)): digest(f) for f in files}


def basis(x):
    return np.maximum(
        0.0, np.minimum(np.asarray(x)[:, None], np.r_[KNOTS[1:], np.inf]) - KNOTS
    )


def probabilities(x, slopes):
    return -np.expm1(-(basis(x) @ slopes))


def objective(s, exposure, positive):
    z = positive @ s
    p = -np.expm1(-z)
    loss = (
        exposure @ s
        - np.sum(z + np.log(p))
        + 15.0 * np.sum(s / PRIOR - 1.0 - np.log(s / PRIOR))
    )
    grad = exposure - positive.T @ (1.0 / p) + 15.0 * (1.0 / PRIOR - 1.0 / s)
    return float(loss), grad


def fit(year, previous):
    # Only completed blocks are supplied. No current/future forecast can be added.
    check(
        year in YEARS and [r["year"] for r in previous] == list(range(2004, year, 2)),
        "Invalid training prefix",
    )
    if not previous:
        return PRIOR.copy()
    totals = np.sum([r["exposure"] for r in previous], axis=0)
    occupied = basis(np.concatenate([r["occupied"] for r in previous]))

    # Scale objective to keep the constrained solver well-conditioned.
    def target(s):
        loss, g = objective(s, totals, occupied)
        return loss / 100.0, g / 100.0

    d = np.eye(7)[:-1] - np.eye(7)[1:]
    sol = minimize(
        target,
        PRIOR.copy(),
        method="SLSQP",
        jac=True,
        bounds=[(0.005, 1.0)] * 7,
        constraints=[dict(type="ineq", fun=lambda x: d @ x, jac=lambda x: d)],
        options={"ftol": 1e-12, "maxiter": 500},
    )
    check(sol.success and np.isfinite(sol.fun) and (d @ sol.x).min() > -1e-8, str(sol))
    s = np.minimum.accumulate(sol.x)
    # Verify directional optimality at all vertices of the ordered box.
    grad = target(s)[1]
    gap = max(
        float((s - np.where(np.arange(7) < k, 1.0, 0.005)) @ grad) for k in range(8)
    )
    check(gap < 1e-4, f"Optimality gap {gap}")
    return s


@lru_cache(maxsize=1)
def native():
    CACHE.mkdir(parents=True, exist_ok=True)
    lib = CACHE / ("score-" + digest(HERE / "score.cc")[:16] + ".so")
    if not lib.exists():
        temp = lib.with_suffix(f".{os.getpid()}.tmp")
        subprocess.run(
            [
                os.environ.get("CXX", "c++"),
                "-std=c++17",
                "-O3",
                "-fPIC",
                "-shared",
                str(HERE / "score.cc"),
                "-o",
                temp,
            ],
            check=True,
        )
        temp.replace(lib)
    f = ctypes.CDLL(str(lib)).evaluate
    dbl = np.ctypeslib.ndpointer(dtype=np.float64, flags="C_CONTIGUOUS")
    u16 = np.ctypeslib.ndpointer(dtype=np.uint16, flags="C_CONTIGUOUS")
    f.argtypes = [
        ctypes.c_int64,
        dbl,
        u16,
        ctypes.c_double,
        ctypes.c_int,
        dbl,
        dbl,
        dbl,
    ]
    f.restype = ctypes.c_int
    return f


def evaluate(rate, y, q, curves):
    rates = np.ascontiguousarray(rate, dtype=np.float64)
    labels = np.ascontiguousarray(y, dtype=np.uint16)
    pars = np.ascontiguousarray(curves, dtype=np.float64)
    check(
        labels.shape == rates.shape and pars.shape in ((1, 7), (2, 7)), "Wrong shapes"
    )
    check(0 < q <= 1 and np.all((pars > 0) & (pars <= 1)), "Invalid slopes")
    exposure = np.zeros(7)
    scores = np.zeros((len(curves) + 2, 36))
    rc = native()(rates.size, rates, labels, q, len(scores), pars, exposure, scores)
    check(rc == 0 and np.isfinite(scores).all(), "Score failed")
    check(abs(rates.sum() - exposure.sum()) < 1e-7, "Exposure lost")
    check((scores[:, 6::3].sum(axis=1) == rates.size).all(), "Wrong denominator")
    return scores, exposure, rates[labels > 0]


def catalog():
    targets = {}
    for name in ["history", "catalog", "confirm-2026"]:
        with (ROOT / f"data/{name}.csv").open() as f:
            for row in csv.DictReader(f):
                if float(row["mag"]) < 5.0:
                    continue
                day = date.fromisoformat(row["time"][:10])
                check(day <= date(2026, 12, 21), "Source cutoff")
                t = (day - EPOCH).days
                if day.year >= 2004:
                    targets.setdefault(t, []).append(
                        label(float(row["latitude"]), float(row["longitude"]))
                    )
    return targets


def deep(model, features):
    z = np.clip(
        (features - np.array(model["center"])) / np.array(model["sd"]), -4.0, 4.0
    )
    anchor = np.clip(linear(model["beta"], z), -0.8, 0.8)
    q = quantize(z)
    a, b = [nonlinear(term, "deep", z, q) for term in model["extra"][3]]
    return np.exp(0.75 * np.clip(anchor + 0.5 * (a + b), -0.8, 0.8))


def get_rows(year, part):
    return np.memmap(UPSTREAM / f"{part}-1-{year}.bin", dtype=ROW, mode="r")


def month(t):
    d = EPOCH + timedelta(days=t)
    return f"{d.year}Q{(d.month - 1) // 3 + 1}"


def window(year, prior, targets, executor):
    check(year in YEARS, "Invalid period")
    ledger = read(SHOWCASE / f"ledger-1-{year}.json")
    a = (date(year, 1, 1) - EPOCH).days
    end = (
        (date(2026, 12, 22) - EPOCH).days
        if year == 2026
        else (date(year + 2, 1, 1) - EPOCH).days
    )
    check([r["t"] for r in ledger] == list(range(a, end)), "Missing daily issue")
    history = read(SHOWCASE / f"ledger-1-{year - 2}.json")
    check(history[-1]["ends"] == a, "Overlapping reference")
    q = (100 + sum(d["occupied"] for d in history)) / (
        100 + sum(d["n"] for d in history)
    )
    s = {k: fit(year, [v[k] for v in prior]) for k in STREAMS}
    print(year, "q", round(q, 5), "delayed slopes", s["delayed"].round(4), flush=True)
    folder = ARCHIVE / f"results/models/1/{year}"
    bg = get_rows(year, "background")
    check(np.array_equal(bg["cell"], np.arange(N)), "Grid order")
    fixed = deep(read(folder / "background.json"), bg["x"])
    model = read(folder / "active.json")
    active = [get_rows(year, part) for part in ("active", "delayed")]
    for rows in active:
        ids = rows["day"].astype(np.int64) * N + rows["cell"]
        check(np.all(ids[1:] > ids[:-1]), "Active duplicate")

    def chunk(start):
        days = ledger[start : start + 24]
        m = len(days)
        raw = subprocess.check_output(
            ["zstd", "-dcq", SHOWCASE / f"world-1-{year}-{start:03d}.zst"]
        )
        enc = np.frombuffer(raw, dtype="<u4").reshape(5, N, m)[4]
        mu = (
            np.bitwise_xor.accumulate(enc, axis=1)
            .view("<f4")
            .T.copy(order="C")
            .astype(np.float64)
        )
        mu *= np.array([d["level"][1] for d in days])[:, None]
        check(
            np.max(
                np.abs(
                    mu.sum(axis=1)
                    - np.array([d["level"][1] * d["due"][1] for d in days])
                )
            )
            < 1e-9,
            "Soon sum",
        )
        label_grid = np.zeros((m, N), dtype=np.uint16)
        for i, d in enumerate(days):
            cells = targets.get(d["t"], [])
            np.add.at(label_grid[i], cells, 1)
            check(
                d["n"] == len(cells) and d["occupied"] == len(set(cells)),
                "Labels disagree",
            )
        rates = [mu]
        for rows, key in zip(active, ("modeled", "delayed"), strict=True):
            lo, hi = rows["day"].searchsorted([days[0]["t"], days[-1]["t"] + 1])
            area = rows[lo:hi]
            loc = (area["day"] - days[0]["t"], area["cell"])
            check(
                len(area) == sum(d[key] for d in days)
                and np.array_equal(label_grid[loc], area["y"]),
                "Gate labels",
            )
            check(np.max(abs(mu[loc] - area["mu"])) < 1e-10, "Gate input")
            forecast = mu * fixed
            forecast[loc] = mu[loc] * deep(model, area["x"])
            rates.append(forecast)
        out = []
        i = 0
        while i < m:
            j = i + 1
            while j < m and month(days[j]["t"]) == month(days[i]["t"]):
                j += 1
            group = {}
            for key, grid in zip(STREAMS, rates, strict=True):
                curves = [s[key]] + ([s["Deep"]] if key == "delayed" else [])
                group[key] = evaluate(grid[i:j], label_grid[i:j], q, curves)
            out.append((month(days[i]["t"]), sum(d["n"] for d in days[i:j]), group))
            i = j
        return out

    blocks = {}
    train = {key: dict(year=year, exposure=np.zeros(7), occupied=[]) for key in STREAMS}
    for parts in executor.map(chunk, range(0, len(ledger), 24)):
        for quarter, events, group in parts:
            row = blocks.setdefault(quarter, {"events": 0})
            row["events"] += events
            for key, (scores, total, occupied) in group.items():
                row.setdefault(key, np.zeros_like(scores))
                row[key] += scores
                train[key]["exposure"] += total
                train[key]["occupied"].extend(occupied.tolist())
    export = {
        "year": year,
        "q": q,
        "slopes": {k: v.tolist() for k, v in s.items()},
        "blocks": {
            quarter: {k: v.tolist() if k in STREAMS else v for k, v in d.items()}
            for quarter, d in blocks.items()
        },
        "training": {
            k: dict(year=year, exposure=v["exposure"].tolist(), occupied=v["occupied"])
            for k, v in train.items()
        },
    }
    return export


def run(rebuild):
    data = manifest()
    store(HERE / "inputs.json", data)
    engine = {
        p: digest(HERE / p) for p in ["run.py", "score.cc", "PLAN.md", "inputs.json"]
    }
    prior = []
    native()
    targets = catalog()
    with ThreadPoolExecutor(max_workers=3) as executor:
        for year in YEARS:
            cache = CACHE / f"{year}.json"
            if cache.exists() and not rebuild:
                result = read(cache)
                check(
                    result["engine"] == engine and year == result["year"], "Stale cache"
                )
            else:
                result = window(year, prior, targets, executor)
                result["engine"] = engine
                store(cache, result)
            prior.append(result["training"])
            print(year, "done", flush=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--rebuild",
        action="store_true",
        help="Recompute each grid and verify archived summaries",
    )
    run(parser.parse_args().rebuild)
