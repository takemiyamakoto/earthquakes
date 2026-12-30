"""Post-fit arithmetic check of the production of score tapes, including probability bands."""

from concurrent.futures import ProcessPoolExecutor
from itertools import product

import numpy as np

from archive import (
    OUT,
    DECISION,
    PHASES,
    HORIZONS,
    table,
    daynum,
    read,
    save,
    actual,
    grids,
)
from score import correction, blockpath

CUTS = np.array([1e-6, 1e-5, 1e-4, 0.001, 0.01, 0.05, 0.1, 0.25, 0.5])


def probability(h, z, high):
    p = -np.expm1(-h)
    se = np.square(p - z)
    ll = np.log(p[z]).sum() - h[~z].sum()
    band = CUTS.searchsorted(p, side="right")
    bins = np.column_stack(
        [np.bincount(band, weights=a, minlength=10) for a in (None, p, z)]
    )
    return np.r_[
        se.sum(),
        ll,
        high.sum(),
        p[high].sum(),
        z[high].sum(),
        se[high].sum(),
        bins.ravel(),
    ]


def check(key):
    h, year = key
    chosen = read(DECISION)["chosen"]
    day, mu, _ = next(grids(h, year, full=False))
    n = actual(day)
    z = n > 0
    worst = np.zeros(3)
    with np.load(blockpath(h, year)) as tape:
        assert tape["t"][0] == day["t"]
        q = tape["q"].item()
        for s in range(2):
            weights, rows, values = correction(h, year, s, chosen)
            pick = rows["day"] == day["t"]
            weights[rows["cell"][pick]] = values[pick]
            forecast = weights.T * mu
            shift = np.log(forecast) - np.log(mu)
            gains = shift @ n + mu.sum() - forecast.sum(axis=1)
            by_method = np.stack(
                [forecast.sum(axis=1), shift @ z, shift @ (n - z)], axis=1
            )
            raw = np.r_[n.sum(), mu.sum(), z.sum(), n @ np.log(mu), by_method.ravel()]
            probs = [probability(q * mu, z, q * mu >= np.log(2))]
            for rate, (amplitude, dispersion) in zip(
                forecast[:3], tape["curves"][s], strict=True
            ):
                hazard = np.log1p(dispersion * amplitude * rate) / dispersion
                probs.append(probability(hazard, z, q * rate >= np.log(2)))
            probs.append(probability(q * forecast[2], z, q * forecast[2] >= np.log(2)))
            for j, (name, estimate) in enumerate(
                zip(("raw", "gains", "probs"), (raw, gains, probs), strict=True)
            ):
                diff = np.abs(tape[name][s, 0] - estimate)
                if not np.all(diff < 1e-7):
                    raise ArithmeticError((key, name, diff.max()))
                worst[j] = max(worst[j], diff.max())
    return worst


def july():
    samples = []
    for kind in ("active", "delayed"):
        a = table(kind, 1, 2026)
        b = a[(a["day"] == daynum(2026, 7, 17)) & (a["cell"] == 81186)]
        assert len(b) == 1 and b[0]["y"] == 10
        samples.append(b)
    np.testing.assert_array_equal(*samples)
    return dict(
        identicalArchivedInputs=True, features=len(samples[0]["x"][0]), count=10
    )


if __name__ == "__main__":
    keys = list(product(HORIZONS, sum(PHASES.values(), ())))
    with ProcessPoolExecutor(3) as pool:
        worst = np.max(list(pool.map(check, keys)), axis=0)
    result = dict(
        firstIssueEachBlock=len(keys),
        reportingScenarios=2,
        cellsPerIssue=130392,
        maxErrors=dict(
            zip(("raw", "gains", "probabilities"), worst.tolist(), strict=True)
        ),
        july17=july(),
    )
    save(OUT / "audit.json", result)
    print(result)
