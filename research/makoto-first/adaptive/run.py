"""Apply fixed actions. Store exact changes to the previous full-grid census."""

from concurrent.futures import ProcessPoolExecutor
import sys
import numpy as np
import records as r
import policy as p

MODES = ("direct", "local")
ALL = tuple(f"{mode}-{kind}" for mode in MODES for kind in p.KINDS)
SOURCE = 7


def path(h, y):
    return r.CACHE / f"score-{h}-{y}.npz"


def conserve(m, ratio, idx):
    before = np.bincount(idx, weights=m)
    after = np.bincount(idx, weights=m * ratio)
    factor = np.divide(before, after, out=np.ones_like(before), where=after > 0)
    result = ratio * factor[idx]
    actual = np.bincount(idx, weights=m * result)
    err = np.abs(actual - before).max()
    if err > 1.0e-10 or not np.all(result > 0):
        raise ValueError("Regional mass changed")
    return result, err


def checkfirst(h, y, s, rows, raw, grids, ratio, baseline):
    """Reconstruct the entire opening issue independently, including all fixed cells."""
    c = r.c
    d, mu = next(r.source(h, y))
    n = c.a.actual(d)
    tape = c.a.dynamic(h, y, s)
    start = tape[: tape["day"].searchsorted(d["t"] + 1)].copy()
    del tape

    def factor(x, part):
        fit = c.read(c.a.OUT / f"models/{h}-{y}-{part}.json")
        z = c.oldfit.standardized(x, fit)
        shift = 0.8 * np.clip(c.oldfit.design(z) @ fit["beta"], -0.8, 0.8)
        return np.exp(
            shift * (0.25 if h == 30 or (h == 7 and part == "dynamic") else 1.0)
        )

    fixed = factor(c.a.table("background", h, y)["x"].astype(float), "fixed")
    dynamic = factor(start["z"].astype(float) / 32, "dynamic")
    anchor = mu * c.factor((fixed, start, dynamic), d["t"])
    prob = c.p0(h, anchor, c.curves(h, y)[s])
    prior = prob + prob * (1 - prob) * (ratio[:, 2] - 1) + (anchor - prob) * ratio[:, 5]
    del anchor, prob
    cells = start["cell"]
    first = rows[: len(cells)]
    assert np.all(first["day"] == 0)
    np.testing.assert_array_equal(first["y"], n[cells])
    np.testing.assert_allclose(first["mass"], prior[cells], atol=0, rtol=1.0e-13)
    np.testing.assert_allclose(
        [prior.sum(), np.sum(n * np.log(prior / mu) + mu - prior)],
        baseline[:2],
        rtol=0,
        atol=1.0e-9,
    )
    discrepancies = []
    for k, kind in enumerate(p.KINDS):
        new = prior.copy()
        new[cells] *= np.exp(p.logmove(first, grids[kind]))
        for i in [k, k + len(p.KINDS)]:
            if i >= len(p.KINDS):
                ix = r.REGION[cells]
                b = np.bincount(ix, weights=prior[cells])
                a = np.bincount(ix, weights=new[cells])
                new[cells] *= b[ix] / a[ix]
            value = np.sum(n * np.log(new / mu) + mu - new)
            discrepancies.extend(
                [
                    abs(value - baseline[1] - raw[0, i, 0]),
                    abs(new.sum() - baseline[0] - raw[0, i, 1]),
                ]
            )
    assert max(discrepancies) < 1.0e-9
    return max(discrepancies)


def step(y):
    assert y in sum(r.PHASES.values(), ()) and (y < 2014 or r.LOCK.exists())
    model = r.c.read(p.modelpath(y))
    assert model["year"] == y and model["lastBlock"] == y - 2
    grids = p.grids(model)
    ratio = r.earlier.ratios(y)
    for h in r.H:
        with np.load(r.previous(h, y)) as base:
            t, quarters, baseline = base["t"], base["quarters"], base["daily"]
        q, codes = np.unique((t / 91.3125).astype(int), return_inverse=True)
        np.testing.assert_array_equal(q, quarters)
        np.testing.assert_array_equal(t, [d["t"] for d in r.c.a.ledger(h, y)])
        areas = np.zeros((2, len(q), r.NR, len(ALL)))
        raw = np.zeros((2, len(t), len(ALL), 3))
        errors = np.zeros((2, 2))
        count = np.zeros((2, 3))
        for s in range(2):
            rows = r.get(h, y, s)
            day = rows["day"].astype(int)
            region = rows["region"]
            m = rows["mass"].copy()
            count[s] = [len(rows), rows["y"].sum(), m.sum()]
            by_day = day * r.NR + region
            by_q = codes[day] * r.NR + region
            for j, key in enumerate(p.KINDS):
                move = np.exp(p.logmove(rows, grids[key]))
                local, err = conserve(m, move, by_day)
                errors[s, 0] = max(errors[s, 0], err)
                for mode, z in enumerate((move, local)):
                    k = j + len(p.KINDS) * mode
                    exposure = m * (z - 1)
                    log = np.log(z)
                    change = rows["y"] * log - exposure
                    for detail, value in enumerate(
                        (change, exposure, log * (rows["y"] > 0))
                    ):
                        raw[s, :, k, detail] = np.bincount(day, value, minlength=len(t))
                    areas[s, :, :, k] = np.bincount(
                        by_q, change, minlength=r.NR * len(q)
                    ).reshape(len(q), r.NR)
            errors[s, 1] = checkfirst(
                h, y, s, rows, raw[s], grids, ratio, baseline[s, 0, SOURCE]
            )
        np.testing.assert_allclose(
            areas.sum((1, 2)), raw[:, :, :, 0].sum(1), atol=1.0e-9, rtol=0
        )
        np.testing.assert_allclose(raw[:, :, len(p.KINDS) :, 1], 0, atol=1.0e-10)
        r.write(
            path(h, y),
            t=t,
            quarters=quarters,
            areas=areas,
            raw=raw,
            errors=errors,
            count=count,
        )
        print("scored", h, y, errors.max(), flush=True)


if __name__ == "__main__":
    phase = sys.argv[1]
    if phase != "dev":
        import lock

        lock.check()
    p.train(phase)
    with ProcessPoolExecutor(3) as pool:
        list(pool.map(step, r.PHASES[phase]))
