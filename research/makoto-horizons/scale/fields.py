"""Cross-scale inputs and Poisson Fisher score moments from past forecast grids."""

from datetime import date
from functools import cache
from pathlib import Path
import io
import sys
import numpy as np

HERE = Path(__file__).resolve().parent
OUT = HERE / "results"
ROOT = HERE.parents[2]
PREV = ROOT / "research/reliability-next"
sys.path[:0] = [str(HERE), str(PREV)]
import archive as data  # noqa: E402

CACHE = ROOT / ".cache/makoto-horizons/v1/scale"
LOCK = OUT / "choice.json"
H = (7, 30)
REGIONS = data.regions()
NREG = int(REGIONS.max()) + 1
NP = 5
DIM = 2 * NP
STEP = 16
SIZE = 8 * STEP + 1
HIST = (NP, SIZE * SIZE, DIM + 2)


def getpath(h, year):
    return CACHE / f"fields-{h}-{year}.npz"


def save_arrays(path, **kwargs):
    file = io.BytesIO()
    np.savez_compressed(file, **kwargs)
    data.exact(path, file.getvalue())


def quantize(x):
    if not np.all(np.isfinite(x)):
        raise ArithmeticError("nonfinite input")
    return np.rint(np.asarray(x) * STEP).clip(-4 * STEP, 4 * STEP).astype(np.int16)


def indices(z):
    assert z.dtype == np.int16 and z.ndim == 2 and z.shape[1] == DIM
    # Two coordinates in [-64,64] give an index between 0 and 16640.
    return (z[:, ::2] + 4 * STEP) * SIZE + z[:, 1::2] + 4 * STEP


def base(b):
    z = np.zeros((len(b), DIM), dtype=np.int16)
    z[:, 4:6] = quantize(b[:, [13, 8]])
    z[:, 8:] = quantize(2 * b[:, 14:16])
    z[:, 7] = -2 * STEP
    return z


def timely(d, daily):
    if (
        d["t"] != daily["t"]
        or daily["ends"] != d["t"] + 1
        or d["ends"] - d["t"] not in H
    ):
        raise ValueError("Mismatched issue")
    return d["ends"] - d["t"]


def predictors(z, h, m, m1, steady, region=REGIONS):
    # Same assumed publication time, one-day forecasts issued on this morning alone.
    if np.any(m <= 0) or np.any(m1 <= 0):
        raise ValueError("Nonpositive count")
    z = z.copy()
    total1 = np.bincount(region, m1)
    total = np.bincount(region, m)
    occupied = total > 0
    r = np.zeros(len(total))
    r[occupied] = np.log(total1[occupied] * h / total[occupied])
    log = np.log(m / h)
    z[:, :4] = quantize(
        np.column_stack(
            (np.log(h * m1 / m), r[region], (log + 8) / 2, (log - steady) / 2)
        )
    )
    return z


def recent(z, rows):
    c = rows["cell"]
    z[c, 6] = quantize(rows["x"][:, 4])
    z[c, 7] = quantize(rows["x"][:, 15])


def combine(z, normal, delayed):
    # Outcomes never determine indexing. Reuse the forecast if the inputs are identical.
    recent(z, normal)
    c = np.union1d(normal["cell"], delayed["cell"])
    q = z[c].copy()
    q[:, 6] = 0
    q[:, 7] = -2 * STEP
    ix = c.searchsorted(delayed["cell"])
    q[ix, 6] = quantize(delayed["x"][:, 4])
    q[ix, 7] = quantize(delayed["x"][:, 15])
    use = np.any(q != z[c], axis=1)
    return z, c[use], q[use]


def samples(h, year, source=data.grids):
    assert h in H and (year < 2014 or LOCK.exists())
    b = data.table("background", h, year)
    assert np.array_equal(b["cell"], np.arange(data.N))
    z0 = base(b["x"])
    active = [data.table(k, h, year) for k in ("active", "delayed")]
    issue = iter(source(1, year, False))
    for d, m, _ in source(h, year, False):
        while True:
            daily, m1, _ = next(issue)
            if daily["t"] >= d["t"]:
                break
        assert timely(d, daily) == h
        z = predictors(z0, h, m, m1, b["x"][:, 0])
        rows = []
        for a, key in zip(active, ("modeled", "delayed"), strict=True):
            left, right = a["day"].searchsorted((d["t"], d["t"] + 1))
            r = a[left:right]
            assert len(r) == d[key] and np.array_equal(m[r["cell"]], r["mu"])
            rows.append(r[["cell", "x"]])
        z, cells, q = combine(z, *rows)
        yield d, m, z, cells, q


def moment(hist, z, m, y):
    idx = indices(z).T.copy()
    w = m * 0.25
    weight = np.column_stack([w, y * 0.25, z * (w / STEP)[:, None]]).T.copy()
    for p, ii in enumerate(idx):
        for j, mass in enumerate(weight):
            hist[p, :, j] += np.bincount(ii, weights=mass, minlength=SIZE * SIZE)


def accumulate(hist, z, cells, q, m, y):
    scale = np.full(len(m), 2.0)
    scale[cells] = 1
    moment(hist, z, scale * m, scale * y)
    if len(cells):
        moment(hist, q, m[cells], y[cells])


def block(h, year, score=None):
    hist = np.zeros(HIST)
    events = 0
    total = 0.0
    for i, (d, m, z, cells, q) in enumerate(samples(h, year)):
        y = data.actual(d)
        if score is not None:
            score(i, d, m, z, cells, q, y)
        accumulate(hist, z, cells, q, m, y)
        events += int(y.sum())
        total += float(m.sum())
    assert i + 1 == len(data.ledger(h, year))
    np.testing.assert_allclose(hist[:, :, 0].sum(1), total / 2, rtol=0, atol=1e-7)
    np.testing.assert_allclose(hist[:, :, 1].sum(1), events / 2, rtol=0, atol=1e-7)
    save_arrays(getpath(h, year), hist=hist)
    print("fields", h, year, events, round(total, 3), flush=True)
    return hist


@cache
def prior(y):
    assert y in data.BLOCKS and y < 2026
    buf = np.zeros(HIST)
    for h in H:
        assert data.ledger(h, y)[-1]["ends"] <= data.daynum(y + 2)
        with np.load(getpath(h, y)) as f:
            buf += f["hist"]
    return buf


def table(y):
    assert y in data.BLOCKS and y >= 2004
    return sum((prior(b) for b in range(2000, y, 2)), np.zeros(HIST))


def warm(key):
    block(*key)


if __name__ == "__main__":
    from concurrent.futures import ProcessPoolExecutor
    from itertools import product

    print(date.today().isoformat())
    with ProcessPoolExecutor(max_workers=2) as pool:
        list(pool.map(warm, product(H, (2000, 2002))))
