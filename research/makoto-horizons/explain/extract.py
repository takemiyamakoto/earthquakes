"""Reconstruct head-specific exposures and event log gradients at fixed forecasts."""

from pathlib import Path
import sys
from concurrent.futures import ProcessPoolExecutor
import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent))
import common as c  # noqa: E402
import learn  # noqa: E402

assert Path(learn.__file__).resolve() == HERE.parent / "learn.py"
CACHE = c.CACHE / "explain"
REF = ("anchor", "separate-ridge")
H = (7, 30)


def path(y, h):
    return CACHE / f"{y}-{h}.npz"


def one(y):
    coef = learn.ratios(y)[:, :6]
    for h in H:
        params = c.curves(h, y)
        sources = [c.old(h, y, s) for s in range(2)]
        # Exposures over the entire grid. Logs need evaluation only for occupied cells.
        mu = np.zeros((2, c.N, 2))
        logs = np.zeros((2, 2, 2, c.N, 2))
        for d, m, _ in c.a.grids(h, y, False):
            n = c.a.actual(d)
            ix = np.flatnonzero(n)
            for s in range(2):
                base = m * c.factor(sources[s], d["t"])
                p = c.p0(h, base, params[s])
                mu[s, :, 0] += p * (1 - p)
                mu[s, :, 1] += base - p
                phi = np.column_stack((p[ix] * (1 - p[ix]), base[ix] - p[ix]))
                chosen = base[ix] + np.sum((coef[ix][:, [2, 5]] - 1) * phi, 1)
                ridge = base[ix] + np.sum((coef[ix][:, [0, 3]] - 1) * phi, 1)
                for j, ref in enumerate((base[ix], ridge)):
                    diff = chosen - ref
                    slope = np.divide(
                        np.log1p(diff / ref), diff, out=1 / ref, where=diff != 0.0
                    )
                    logs[s, j, 0, ix] += phi * slope[:, None]
                    logs[s, j, 1, ix] += phi * ((n[ix] - 1) * slope)[:, None]
        c.pack(path(y, h), mu=mu, logs=logs, coef=coef)
        print(y, h, flush=True)
        del sources


if __name__ == "__main__":
    CACHE.mkdir(parents=True, exist_ok=True)
    with ProcessPoolExecutor(2) as pool:
        list(pool.map(one, (*c.PERIOD["replay"], 2026)))
