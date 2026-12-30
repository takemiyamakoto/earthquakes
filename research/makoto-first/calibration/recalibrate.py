"""Exact full-census paired calibration of the archived two-part forecasts."""

import ctypes
from concurrent.futures import ProcessPoolExecutor, ThreadPoolExecutor
from collections import deque
import subprocess
import sys
from time import monotonic

from curve import (
    HERE,
    OLD,
    SCRATCH,
    GRID,
    STARTS,
    M,
    F,
    check,
    fit,
    reference,
    read,
    digest,
    save,
)
import numpy as np

sys.path.insert(0, str(OLD))
import common as old  # noqa: E402
import learn  # noqa: E402

BINARY = SCRATCH / "recal.so"
OFFSETS = (0, 5, 6, 7)
SOURCES = (
    "PLAN.md",
    "PLAN.sha256",
    "curve.py",
    "recal.cc",
    "recalibrate.py",
    "assess.py",
    "dev.json",
    "dev-scores.json",
)


def require_plan():
    check(
        digest(HERE / "PLAN.md") == (HERE / "PLAN.sha256").read_text().split()[0],
        "plan",
    )
    check(
        digest(OLD / "results/choice.json")
        == "811b0c98fa03a3a14e4705f9488b75a915cabc5daaadc288e5bc92ada788cba8",
        "older choice",
    )


def build():
    SCRATCH.mkdir(parents=True, exist_ok=True)
    subprocess.run(
        [
            "clang++",
            "-std=c++17",
            "-Wall",
            "-Werror",
            "-O3",
            "-fPIC",
            "-shared",
            str(HERE / "recal.cc"),
            "-o",
            str(BINARY),
        ],
        check=True,
    )


def evaluator():
    run = ctypes.CDLL(str(BINARY)).grade
    array = np.ctypeslib.ndpointer

    def a(shape, dtype=np.float64, out=False):
        flags = "C_CONTIGUOUS,ALIGNED" + (",WRITEABLE" if out else "")
        return array(dtype=dtype, shape=shape, flags=flags)

    run.argtypes = [
        ctypes.c_int,
        ctypes.c_int,
        a((GRID,)),
        a((GRID,), np.int16),
        a((GRID,)),
        a((GRID, 9)),
        a((3,)),
        a((4, M)),
        a((4, F), out=True),
        a((4, M, 3), out=True),
    ]
    run.restype = ctypes.c_int
    return run


def check_native(values, truth, tol=1e-7):
    peak = float(np.abs(values - truth).max())
    check(
        peak < tol,
        (
            "arithmetic",
            peak,
            np.unravel_index(np.abs(values - truth).argmax(), values.shape),
        ),
    )
    return peak


def score(span, year, beta, job, coef=None, pool=None):
    start = monotonic()
    params = old.curves(span, year)
    if coef is None:
        coef = learn.ratios(year)
    earlier = [old.old(span, year, s) for s in (0, 1)]
    ledger = old.a.ledger(span, year)
    tape = old.CACHE / f"replay-{span}-{year}.npz"
    with np.load(tape, allow_pickle=False) as store:
        np.testing.assert_array_equal(store["t"], [d["t"] for d in ledger])
        truth = store["daily"][:, :, list(OFFSETS)]
    rows = np.zeros((2, len(ledger), 4, F))
    moments = np.zeros((2, len(ledger), 4, M, 3))

    def one(i, d, soon):
        check_err = 0.0
        check(
            d == ledger[i]
            and d["ends"] <= min(old.a.daynum(year + 2), old.a.daynum(2026, 12, 22)),
            "clock",
        )
        n = old.a.actual(d)
        for s in (0, 1):
            v = old.factor(earlier[s], d["t"])
            current, stats = rows[s, i], moments[s, i]
            code = job(GRID, span, soon, n, v, coef, params[s], beta[s], current, stats)
            check(code == 0, ("native", code, span, year, i, s))
            if i == 0:
                expected, info = reference(
                    soon, soon * v, params[s], coef, n, beta[s], span
                )
                check_err = max(
                    check_err,
                    check_native(current, expected),
                    check_native(stats, info),
                )
        return check_err

    # Concurrency changes only the order in which independent rows are filled.
    # Reductions below always follow the ordered issue array.
    queue = deque()
    check_err = 0.0
    for i, (d, soon, _) in enumerate(old.a.grids(span, year, False)):
        if not i or pool is None:
            check_err = max(check_err, one(i, d, soon))
        else:
            queue.append(pool.submit(one, i, d, soon))
            if len(queue) >= 72:
                check_err = max(check_err, queue.popleft().result())
    for task in queue:
        check_err = max(check_err, task.result())
    np.testing.assert_array_equal(rows[0, :, 0], rows[1, :, 0])
    np.testing.assert_array_equal(moments[0, :, 0], moments[1, :, 0])
    groups = rows[:, :, :, 8:].reshape(2, len(ledger), 4, 10, 13)
    for col in (0, 7, 10):
        np.testing.assert_array_equal(groups[..., col].sum(-1), GRID)
        check(
            np.all(groups[..., col + 2].sum(-1) == [[z["occupied"]] for z in ledger]),
            "occupancy",
        )
    np.testing.assert_array_equal(groups[..., 0], truth[..., 8::3])
    np.testing.assert_array_equal(groups[..., 2], truth[..., 10::3])
    base_err = max(
        check_native(rows[..., :3], truth[..., [0, 4, 5]]),
        check_native(groups[..., 1], truth[..., 9::3]),
    )
    check_native(groups[..., 5].sum(-1), rows[..., 1] - rows[..., 3])
    check_native(groups[..., 6].sum(-1), rows[..., 4] - rows[..., 2])
    annual = {}
    for y in range(year, min(year + 2, 2027)):
        idx = [old.a.daynum(y) <= d["t"] < old.a.daynum(y + 1) for d in ledger]
        annual[str(y)] = dict(
            issues=sum(idx),
            events=sum(d["n"] for d, m in zip(ledger, idx) if m),
            occupied=sum(d["occupied"] for d, m in zip(ledger, idx) if m),
            totals=rows[:, idx].sum(axis=1).tolist(),
        )
    print(
        "checked",
        span,
        year,
        "seconds",
        round(monotonic() - start, 2),
        "errors",
        check_err,
        base_err,
        flush=True,
    )
    return dict(
        earlier=year - 2 if year > 2008 else None,
        upstream=digest(tape),
        beta=beta.tolist(),
        stats=moments.sum(axis=1).tolist(),
        annual=annual,
        numpyError=check_err,
        baseError=base_err,
    )


def horizon(item):
    phase, span = item
    require_plan()
    history = {}
    for before in STARTS:
        if before == phase:
            break
        check_lock()
        records = read(f"{before}.json")[str(span)]
        for year in STARTS[before]:
            history[year] = np.array(records[str(year)]["stats"])
    job = evaluator()
    out = {}
    for year in STARTS[phase]:
        out[str(year)] = data = score(span, year, fit(history, year), job)
        history[year] = np.array(data["stats"])
    return out


def rolling(action):
    """Share a year's fixed multipliers across horizons and workers."""
    spans = (1, 7, 30)
    previous = {h: {} for h in spans}
    out = {str(h): {} for h in spans}
    for part in STARTS:
        if part == action:
            break
        check_lock()
        record = read(f"{part}.json")
        for h in spans:
            for y in STARTS[part]:
                previous[h][y] = np.array(record[str(h)][str(y)]["stats"])
    job = evaluator()
    with ThreadPoolExecutor(5) as pool:
        for y in STARTS[action]:
            beta = {h: fit(previous[h], y) for h in spans}
            coef = learn.ratios(y)
            for h in spans:
                value = score(h, y, beta[h], job, coef, pool)
                out[str(h)][str(y)] = value
                previous[h][y] = np.array(value["stats"])
                save(SCRATCH / f"{action}-{h}-{y}.json", value)
    return out


def manifest():
    return {file: digest(HERE / file) for file in SOURCES}


def check_lock():
    record = read("lock.json")
    check(record == manifest(), "changed lock")
    check(
        digest(HERE / "lock.json") == (HERE / "lock.sha256").read_text().split()[0],
        "changed lock hash",
    )


def main(action):
    require_plan()
    if action == "lock":
        save("lock.json", manifest())
        path = HERE / "lock.sha256"
        if not path.exists():
            with path.open("x") as f:
                f.write(digest(HERE / "lock.json") + "  lock.json\n")
        check_lock()
        print(digest(HERE / "lock.json"))
        return
    check(action in STARTS, "phase")
    if action != "dev":
        check_lock()
    if action == "extension":
        check((HERE / "replay-scores.json").is_file(), "finish replay first")
    build()
    if action != "dev":
        save(f"{action}.json", rolling(action))
        return
    items = [(action, h) for h in (1, 7, 30)]
    with ProcessPoolExecutor(3) as pool:
        completed = list(pool.map(horizon, items))
    save(
        f"{action}.json",
        {str(h): data for (_, h), data in zip(items, completed, strict=True)},
    )


if __name__ == "__main__":
    main(sys.argv[1])
