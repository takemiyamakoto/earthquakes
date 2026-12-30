"""Rolling direct binary updates and checks on every archived issue."""

from collections import deque
from concurrent.futures import ThreadPoolExecutor
import ctypes
from datetime import datetime, timezone
from itertools import islice
import io
import subprocess
import sys
from time import monotonic

import numpy as np

from layers import (
    HERE,
    OLD,
    CACHE,
    PERIODS,
    HORIZONS,
    SIZE,
    obs,
    fit,
    learn,
    movement,
    digest,
    SAVE,
    READ,
)
from occ_numpy import reference

N = obs.N
MODELS = (
    "Soon",
    "oldMakoto",
    "halfMakoto",
    "anchor",
    "binaryRidge",
    "binaryCart",
    "binaryMakoto",
)
COLUMNS = 45
LIB = CACHE / "binary.so"
MANIFEST = (
    "PLAN.md",
    "PLAN.sha256",
    "layers.py",
    "occ_numpy.py",
    "binary.cc",
    "occupy.py",
    "binary_scores.py",
    "dev.json",
    "dev-scores.json",
    "fits/2012.json",
)


def native():
    subprocess.run(
        [
            "clang++",
            "-std=c++17",
            "-Wall",
            "-Werror",
            "-fPIC",
            "-shared",
            "-O3",
            HERE / "binary.cc",
            "-o",
            LIB,
        ],
        check=True,
    )
    run = ctypes.CDLL(str(LIB)).issue

    def arr(shape, dtype=np.float64, write=False):
        flags = "C_CONTIGUOUS,ALIGNED" + (",WRITEABLE" if write else "")
        return np.ctypeslib.ndpointer(dtype=dtype, shape=shape, flags=flags)

    run.argtypes = [
        ctypes.c_int,
        arr(N),
        arr(N),
        arr((N, 9)),
        arr(N),
        arr(N),
        arr(N, np.int32),
        arr(N, np.int32),
        arr(N, np.int16),
        arr(3),
        arr((N, 7)),
        arr(26460),
        arr((SIZE, 3)),
        arr((7, COLUMNS), write=True),
        arr((SIZE, 2), write=True),
    ]
    run.restype = ctypes.c_int
    return run


def error(a, b):
    peak = float(np.max(np.abs(a - b)))
    if not peak < 1e-7:
        raise ValueError(
            ("discrepancy", peak, np.unravel_index(np.argmax(abs(a - b)), a.shape))
        )
    return peak


def pack(name, **arrays):
    buf = io.BytesIO()
    np.savez(buf, **arrays)
    obs.a.exact(CACHE / name, buf.getvalue())


def issue_inputs(h, s, day, soon, r, src, steady, params):
    t = day["t"]
    rec = src[1]
    offset = obs.c.factor(src, t)
    report = obs.reports(rec, t)
    m = soon * offset
    b = obs.c.p0(h, m, params)
    a = b + b * (1 - b) * (r[:, 2] - 1)
    prior = a + (m - b) * r[:, 5]
    if h == 30:
        full = offset**4
    elif h == 7:
        i, j = rec["day"].searchsorted([t, t + 1])
        selected = rec["cell"][i:j]
        full = offset.copy()
        full[selected] = offset[selected] ** 4
    else:
        full = offset
    anchor = prior * ((soon * full) / prior) ** 0.4
    return offset, anchor, soon / (steady * h), report


def census(pool, engine, y, h, steady, profile, r, effect, mark, model):
    start = monotonic()
    move = movement(h, model)
    params = obs.c.curves(h, y)
    sources = [obs.c.old(h, y, s) for s in range(2)]
    days = obs.a.ledger(h, y)
    table = np.zeros((2, len(days), 7, COLUMNS))
    stats = np.zeros((SIZE, 2))
    errs = []

    def batch(first, chunk):
        summed = np.zeros_like(stats)
        check = 0.0
        for i, (d, soon, _) in enumerate(chunk, first):
            assert days[i] == d and d["ends"] <= min(
                obs.a.daynum(y + 2), obs.a.daynum(2026, 12, 22)
            )
            n = obs.a.actual(d)
            for s in range(2):
                offset, anchor, rel, report = issue_inputs(
                    h, s, d, soon, r, sources[s], steady, params[s]
                )
                args = (
                    h,
                    soon,
                    offset,
                    r,
                    anchor,
                    rel,
                    report,
                    profile,
                    n,
                    params[s],
                    effect,
                    mark,
                    move,
                )
                target = table[s, i]
                local = np.zeros_like(stats) if i == 0 else summed
                code = engine(*args, target, local)
                if code:
                    raise ValueError(("native", code, h, y, i, s))
                if i == 0:
                    expected, info = reference(*args)
                    check = max(check, error(target, expected), error(local, info))
                    summed += local
        return check, summed

    source = obs.a.grids(h, y, False)
    tasks = deque()
    for i in range(0, len(days), 12):
        tasks.append(pool.submit(batch, i, list(islice(source, 12))))
        while tasks and (len(tasks) > 7 or i + 12 >= len(days)):
            err, moments = tasks.popleft().result()
            errs.append(err)
            stats += moments
    assert next(source, None) is None
    oldpath = obs.CACHE / f"scores-{h}-{y}.npz"
    with np.load(oldpath, allow_pickle=False) as earlier:
        np.testing.assert_array_equal(earlier["t"], [d["t"] for d in days])
        old = earlier["daily"][:, :, [0, 7, 11]]
    # The old count cap and fixed old high group differ across scenarios.
    keep = np.delete(np.arange(COLUMNS), [2, 44])
    np.testing.assert_array_equal(table[0, :, 0, keep], table[1, :, 0, keep])
    np.testing.assert_array_equal(table[:, :, :, 5:35:3].sum(-1), N)
    assert np.all(table[:, :, :, 7:35:3].sum(-1) == [[d["occupied"]] for d in days])
    vintage = max(
        error(table[:, :, :3, :2], old[..., 4:6]),
        error(table[:, :, :3, 5:35], old[..., 8:38]),
    )
    if h != 1:
        np.testing.assert_array_equal(table[:, :, 1], table[:, :, 3])
    pack(f"score-{h}-{y}.npz", daily=table, stats=stats)
    annual = {}
    for yr in range(y, min(y + 2, 2027)):
        pick = [obs.a.daynum(yr) <= d["t"] < obs.a.daynum(yr + 1) for d in days]
        block = [d for d, k in zip(days, pick) if k]
        annual[str(yr)] = dict(
            issues=len(block),
            events=sum(d["n"] for d in block),
            occupied=sum(d["occupied"] for d in block),
            totals=table[:, pick].sum(1).tolist(),
        )
    out = dict(
        annual=annual,
        numpyError=max(errs),
        priorError=vintage,
        prior=digest(oldpath),
        cache=digest(CACHE / f"score-{h}-{y}.npz"),
    )
    print(
        "verified", h, y, round(monotonic() - start, 2), vintage, max(errs), flush=True
    )
    return out, stats


def manifest():
    return {k: digest(HERE / k) for k in MANIFEST}


def check_lock():
    assert digest(HERE / "lock.json") == (HERE / "lock.sha256").read_text().split()[0]
    assert READ(HERE / "lock.json")["files"] == manifest()


def run(phase):
    assert digest(HERE / "PLAN.md") == (HERE / "PLAN.sha256").read_text().split()[0]
    assert READ(OLD / "results/choice.json")["choice"] == "half"
    if phase == "lock":
        if not (HERE / "lock.json").exists():
            SAVE(
                HERE / "lock.json",
                dict(utc=datetime.now(timezone.utc).isoformat(), files=manifest()),
            )
            with (HERE / "lock.sha256").open("x") as f:
                f.write(digest(HERE / "lock.json") + "  lock.json\n")
        check_lock()
        print(digest(HERE / "lock.json"), flush=True)
        return
    assert phase in PERIODS
    if phase != "dev":
        check_lock()
    if phase == "extension":
        assert (HERE / "replay-scores.json").is_file()
    CACHE.mkdir(parents=True, exist_ok=True)
    engine = native()
    hist = {}
    for part in PERIODS:
        if phase == part:
            break
        before = READ(HERE / f"{part}.json")["windows"]
        for y in PERIODS[part]:
            items = []
            for h in HORIZONS:
                file = CACHE / f"score-{h}-{y}.npz"
                assert digest(file) == before[str(y)][str(h)]["cache"]
                with np.load(file, allow_pickle=False) as rec:
                    items.append(rec["stats"])
            hist[y] = np.array(items)
    out = {}
    with ThreadPoolExecutor(4) as pool:
        for y in PERIODS[phase]:
            print("starting", phase, y, flush=True)
            model = learn(y, hist)
            if model is not None:
                SAVE(HERE / f"fits/{y}.json", model)
            steady, profile = obs.state(obs.previous.load(y))
            r = obs.previous.ratios(y)
            effect, _ = fit.tables(y, 1)
            out[str(y)] = {}
            state = []
            for h in HORIZONS:
                raw = obs.mark_inputs(np.arange(np.prod(obs.SHAPE)), h)
                mark = np.ascontiguousarray(fit.apply(fit.model(y, "mark"), raw)[:, 2])
                data, stats = census(
                    pool, engine, y, h, steady, profile, r, effect, mark, model
                )
                out[str(y)][str(h)] = data
                state.append(stats)
            hist[y] = np.array(state)
    SAVE(HERE / f"{phase}.json", dict(models=MODELS, windows=out))


if __name__ == "__main__":
    run(sys.argv[1])
