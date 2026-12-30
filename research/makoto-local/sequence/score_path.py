"""Incremental log scores on the archived whole-grid census."""

from concurrent.futures import ProcessPoolExecutor
import sys
import numpy as np
import trail as t
import learner as l

SOURCE = 11
METHODS = len(l.NAMES)
NR = t.r.NR


def prior(h, y):
    return t.o.CACHE / f"scores-{h}-{y}.npz"


def path(h, y):
    return t.CACHE / f"score-{h}-{y}.npz"


def project(rows, lookup, times, quarters):
    n = len(times)
    day = rows["day"].astype(int)
    q = np.searchsorted(quarters, (times / 91.3125).astype(int))
    assert day.min() == 0 and day.max() == n - 1
    ids = q[day] * NR + rows["region"]
    daily = np.zeros((n, METHODS, 4))
    area = np.zeros((len(quarters), NR, METHODS))
    for start in range(0, len(rows), 131072):
        sl = slice(start, start + 131072)
        u = l.adjustments(rows[sl], lookup)
        m = rows["mass"][sl]
        y = rows["n"][sl]
        for k, log in enumerate(u.T):
            cost = m * np.expm1(log)
            gain = y * log - cost
            values = (cost, gain, log * (y > 0), log * (y - (y > 0)))
            for j, x in enumerate(values):
                daily[:, k, j] += np.bincount(day[sl], x, minlength=n)
            area[:, :, k] += np.bincount(
                ids[sl], gain, minlength=len(quarters) * NR
            ).reshape(len(quarters), NR)
    np.testing.assert_allclose(
        daily[:, :, 1],
        daily[:, :, 2] + daily[:, :, 3] - daily[:, :, 0],
        atol=1.0e-10,
        rtol=0,
    )
    np.testing.assert_allclose(
        area.sum((0, 1)), daily[:, :, 1].sum(0), atol=1.0e-9, rtol=0
    )
    return daily, area


def step(y):
    assert y in sum(t.PHASES.values(), ()) and (y < 2014 or t.LOCK.exists())
    model = t.c.read(l.modelpath(y))
    assert model["through"] == y - 1
    lookup = l.compile_lookups(model)
    for h in t.DAYS:
        with np.load(prior(h, y)) as old:
            times = old["t"]
            quarters = old["quarters"]
        np.testing.assert_array_equal(times, [d["t"] for d in t.a.ledger(h, y)])
        daily, areas, counts = [], [], []
        for s in range(2):
            rows = t.inputs(h, y, s)
            d, a = project(rows, lookup, times, quarters)
            daily.append(d)
            areas.append(a)
            counts.append([len(rows), rows["n"].sum(), rows["mass"].sum()])
        t.write(
            path(h, y),
            t=times,
            quarters=quarters,
            daily=daily,
            areas=areas,
            dynamic=counts,
        )
        print("score", h, y, flush=True)


if __name__ == "__main__":
    phase = sys.argv[1]
    if phase != "dev":
        import seal_sequence

        seal_sequence.check()
    with ProcessPoolExecutor(4) as pool:
        list(pool.map(step, t.PHASES[phase]))
