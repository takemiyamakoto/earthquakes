"""Recompute all activity scores, then rank the exact same cells under each method."""

import ctypes as ct
import numpy as np
import trail as t
import learner as l
import score_path as s
import sequence_report as sr


def path(y):
    return t.CACHE / f"coverage-{y}.npz"


def fields(y, h, effects, steady, ratios):
    fixed = t.c.read(t.a.OUT / f"models/{h}-{y}-fixed.json")
    x = t.a.table("background", h, y)["x"].astype(float)
    z = t.c.oldfit.standardized(x, fixed)
    b = 0.8 * np.clip(t.c.oldfit.design(z) @ fixed["beta"], -0.8, 0.8)
    return np.column_stack(
        (
            np.exp(b),
            np.exp(0.25 * b if h == 30 else b),
            ratios[:, 2],
            ratios[:, 5],
            steady,
            np.exp(0.5 * effects[:, 2]),
            np.exp(0.5 * effects[:, 5]),
            np.ones(t.N),
        )
    )


def census(y):
    op = ct.CDLL(str(t.CACHE / "coverage.so")).check
    op.argtypes = [ct.c_int] + [ct.c_void_p] * 4 + [ct.c_int] + [ct.c_void_p] * 4
    choice = sr.selection()["choice"]
    j = l.NAMES.index(f"sequence-{choice}-ridge")
    lookup = l.compile_lookups(t.c.read(l.modelpath(y)))
    effects, _ = t.activity.tables(y, 1)
    steady, _ = t.o.state(t.o.previous.load(y))
    ratios = t.o.previous.ratios(y)
    store = {}
    for h in t.DAYS:
        f = fields(y, h, effects, steady, ratios)
        theta = t.c.curves(h, y)
        tapes = []
        with np.load(s.prior(h, y)) as data:
            daily = data["daily"][:, :, s.SOURCE]
        for i in (0, 1):
            raw = t.a.dynamic(h, y, i)
            rows = t.inputs(h, y, i)
            cells = raw["cell"].astype(np.int32)
            masses = rows["mass"].copy()
            day = rows["day"].copy()
            adj = np.empty((len(rows), 3))
            for start in range(0, len(rows), 65536):
                sl = slice(start, start + 65536)
                adj[sl] = np.exp(l.adjustments(rows[sl], lookup)[:, j : j + 3])
            tapes.append((day, cells, masses, adj))
            del raw, rows
        out = np.zeros((2, daily.shape[1], 10))
        for k, (d, mu) in enumerate(t.r.source(h, y)):
            n = t.a.actual(d)
            for i, (day, cells, masses, adj) in enumerate(tapes):
                lo, hi = day.searchsorted([k, k + 1])
                args = (
                    mu,
                    n,
                    f,
                    theta[i],
                    cells[lo:hi],
                    masses[lo:hi],
                    adj[lo:hi],
                    out[i, k],
                )
                assert all(x.flags.c_contiguous for x in args)
                ptr = [z.ctypes.data for z in args]
                if op(h, *ptr[:4], int(hi - lo), *ptr[4:]):
                    raise ValueError("Cell order changed")
        np.testing.assert_allclose(out[:, :, :2], daily[:, :, :2], rtol=0, atol=1.0e-8)
        np.testing.assert_array_equal(out[:, :, 2:4], daily[:, :, 6:8])
        store[str(h)] = out
        print("coverage", y, h, flush=True)
    t.write(path(y), **store)
