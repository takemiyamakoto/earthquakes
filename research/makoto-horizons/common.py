"""Historical inputs and reconstruction of paired rolling forecast offsets."""

from pathlib import Path
from concurrent.futures import ProcessPoolExecutor
import hashlib
import json
import os
import sys
import io

import numpy as np

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
CACHE = ROOT / ".cache/makoto-horizons/v1"
OUT = HERE / "results"
LOCK = OUT / "choice.json"
OLD = ROOT / "research/reliability-next"
sys.path.insert(0, str(OLD))
import archive as a  # noqa: E402
import model as oldfit  # noqa: E402

DAYS = (1, 7, 30)
MODES = ("revised", "delayed")
PERIOD = dict(
    dev=(2008, 2010, 2012), replay=tuple(range(2014, 2026, 2)), extension=(2026,)
)
HISTORY = (2004, 2006)
N = a.N
read = a.read
save = a.save
digest = a.digest


def years(phase):
    if phase != "dev":
        from freeze import check

        check()
    return PERIOD[phase]


def parallel(func, items, jobs=3):
    with ProcessPoolExecutor(int(os.environ.get("JOBS", jobs))) as pool:
        return list(pool.map(func, items))


def pack(path, **arrays):
    data = io.BytesIO()
    np.savez(data, **arrays)
    a.exact(path, data.getvalue())


def curves(h, y):
    phase = "dev" if y < 2014 else "replay" if y < 2026 else "extension"
    # Extract only the previous, past-fitted probability coefficients.
    source = read(a.OUT / f"{phase}.json")
    return np.array(
        [
            [d["q"], *d["parameters"][0]]
            for s in MODES
            for d in [source[s][str(h)]["curves"][str(y)]]
        ]
    )


def p0(h, m, param):
    q, alpha, k = param
    return -np.expm1(-q * m if h == 30 else -np.log1p(k * alpha * m) / k)


def old(h, y, s, control=False):
    # Merely use the old forecast's unmodified and published coefficients.
    def predict(part, x):
        model = read(a.OUT / f"models/{h}-{y}-{part}.json")
        if control:
            v = oldfit.predict(model, x)
            return np.column_stack([v[k] for k in ("ridge", "cart", "mixed")])
        z = oldfit.standardized(x, model)
        return 0.8 * np.clip(oldfit.design(z) @ model["beta"], -0.8, 0.8)

    fixed = predict("fixed", a.table("background", h, y)["x"].astype(float))
    rec = a.dynamic(h, y, s)
    dynamic = predict("dynamic", rec["z"].astype(float) / 32)
    if control:
        fixed = np.column_stack([fixed, fixed[:, 0] * (0.25 if h == 30 else 1.0)])
        dynamic = np.column_stack([dynamic, dynamic[:, 0] * (0.25 if h > 1 else 1.0)])
    else:
        fixed *= 0.25 if h == 30 else 1.0
        dynamic *= 0.25 if h > 1 else 1.0
    return np.exp(fixed), rec, np.exp(dynamic)


def factor(source, t):
    fixed, rec, values = source
    i, j = rec["day"].searchsorted([t, t + 1])
    out = fixed.copy()
    out[rec["cell"][i:j]] = values[i:j]
    return out


def prepare(year):
    if year >= 2014 and not LOCK.exists():
        raise ValueError("Later inputs require a locked choice")
    cells = np.zeros((N, 4))
    for h in DAYS:
        params = curves(h, year)
        source = [old(h, year, s) for s in range(2)]
        for d, mu, _ in a.grids(h, year, False):
            n = a.actual(d)
            z = n > 0
            cells[:, 2] += 2 * z
            cells[:, 3] += 2 * (n - z)
            for s in range(2):
                m = mu * factor(source[s], d["t"])
                p = p0(h, m, params[s])
                cells[:, 0] += p
                cells[:, 1] += m - p
        del source
    assert cells.min() >= 0
    assert cells[:, 2:].sum() == 2 * sum(
        d["n"] for h in DAYS for d in a.ledger(h, year)
    )
    pack(CACHE / f"mass-{year}.npz", mass=cells / 6.0)
    print("prepared", year, round(cells[:, 2:].sum() / 6, 3), flush=True)


def manifest(data):
    return hashlib.sha256(
        json.dumps(data, sort_keys=True, allow_nan=False).encode()
    ).hexdigest()


if __name__ == "__main__":
    phase = sys.argv[1]
    parallel(prepare, (HISTORY if phase == "dev" else ()) + years(phase))
