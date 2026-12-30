"""Evaluate all complete issues. No current target enters the models or fields."""

from concurrent.futures import ProcessPoolExecutor
import sys
import numpy as np

import fields as f
import learn as l


def path(h, year):
    return f.CACHE / f"scores-{h}-{year}.npz"


def score(h, year, model):
    blocks = l.daily(model)
    ledger = f.data.ledger(h, year)
    times = np.asarray([d["t"] for d in ledger])
    y = np.asarray([d["n"] for d in ledger])
    quarters, tix = np.unique((times / 91.3125).astype(int), return_inverse=True)
    stat = np.zeros((2, len(quarters), f.NREG, 8))
    daily = np.zeros((2, len(times), 8))
    check = np.zeros(2)
    first = 0

    def issue(i, d, m, z, cells, q, obs):
        nonlocal first
        assert d == ledger[i] and y[i] == obs.sum()
        weights = np.exp(l.forecast(z, *blocks))
        alt = np.exp(l.forecast(q, *blocks))
        for s in range(2):
            if s:
                weights[cells] = alt
            for mode, region in enumerate((f.REGIONS, None)):
                factors = l.normalize(m, weights, region)
                pos = obs > 0
                gain = m[:, None] * (1 - factors)
                gain[pos] += np.log(factors[pos]) * obs[pos, None]
                # Under mass conservation the gain is just the log-ratio event sum.
                expected = m @ factors
                error = np.max(np.abs(expected - m.sum()))
                if error > 1e-8:
                    raise ArithmeticError("total changed")
                check[mode] = max(check[mode], error)
                if i == 0:
                    first += 1
                    direct = np.zeros(len(l.METHODS))
                    for j, v in enumerate(factors.T):
                        direct[j] = (
                            obs @ np.log(m * v)
                            - obs @ np.log(m)
                            - (m * v).sum()
                            + m.sum()
                        )
                        if mode == 0:
                            np.testing.assert_allclose(
                                np.bincount(f.REGIONS, m * v),
                                np.bincount(f.REGIONS, m),
                                rtol=0,
                                atol=1e-9,
                            )
                    np.testing.assert_allclose(direct, gain.sum(0), rtol=0, atol=1e-7)
                daily[s, i, 4 * mode : 4 * mode + 4] = gain.sum(0)
                for j, v in enumerate(gain.T):
                    stat[s, tix[i], :, 4 * mode + j] += np.bincount(f.REGIONS, v)

    f.block(h, year, issue)
    np.testing.assert_allclose(daily.sum(1), stat.sum((1, 2)), rtol=0, atol=1e-7)
    assert first == 4
    f.save_arrays(
        path(h, year),
        t=times,
        n=y,
        quarters=quarters,
        gains=daily,
        coarse=stat,
        maxErr=check,
    )
    print(
        "scores",
        h,
        year,
        np.round(daily.sum(1)[:, ::4] / y.sum(), 5).tolist(),
        flush=True,
    )


def run(phase):
    assert phase in f.data.PHASES
    if phase != "dev":
        import study

        study.check()
    with ProcessPoolExecutor(max_workers=2) as pool:
        for y in f.data.PHASES[phase]:
            model = l.fit(y)
            jobs = [pool.submit(score, h, y, model) for h in f.H]
            for job in jobs:
                job.result()


if __name__ == "__main__":
    run(sys.argv[1])
