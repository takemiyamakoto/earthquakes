"""Time-bounded USGS inputs, sparse M3 neighborhoods and old two-part forecasts."""

import csv
import sys
from functools import cache
import numpy as np
from scipy.spatial import cKDTree
from micro import RAW, LEDGER, HERE, ROOT, sha

sys.path.insert(0, str(HERE.parent / "makoto-first"))
import observations as o  # noqa:E402
import fit as prior  # noqa: E402,F401
import evaluate as scored  # noqa: E402,F401
from judge import bootstrap  # noqa:E402,F401

a = o.a
N = o.N
OUT = HERE / "results"
TMP = ROOT / ".cache/makoto-local/v1"
CHOICE = OUT / "choice.json"
DAYS = o.DAYS
MODES = o.MODES
PHASES = o.PERIOD
SAVE, READ = o.SAVE, o.READ
SIZES = (33, 26, 8, 6, 5, 8, 16, 3)
COLUMNS = ("kernel", "rate", "age", "distance", "size", "reports", "history", "days")
RAD = 6371.0
ORIGIN = np.datetime64("1970-01-01", "ms")


def timestamp(t):
    return (
        int((np.datetime64(t.rstrip("Z"), "ms") - ORIGIN).astype(np.int64)) / 86400000.0
    )


def csvs():
    ids = {}
    for path in o.spatial.CATALOGS[:-1]:
        with path.open() as f:
            for row in csv.DictReader(f):
                if float(row["mag"]) >= 4:
                    ids[row["id"]] = row["time"]
    return ids


def catalog():
    book = READ(LEDGER)
    ids = csvs()
    seen = set()
    rows = []
    counts = [0, 0, 0, 0]
    for file, meta in book["files"].items():
        path = RAW / file
        assert sha(path.read_bytes()) == meta["sha256"]
        with path.open() as f:
            for r in csv.DictReader(f):
                if r["type"] != "earthquake" or not 3.0 <= float(r["mag"]) <= 3.99:
                    counts[3] += 1
                    continue
                key = r["id"]
                if key in seen:
                    counts[0] += 1
                    continue
                seen.add(key)
                if key in ids:
                    if ids[key] <= r["time"]:
                        counts[1] += 1
                        continue
                    counts[2] += 1
                t = timestamp(r["time"])
                assert a.daynum(1990) <= t < a.daynum(2026, 12, 22)
                rows.append(
                    (t, float(r["latitude"]), float(r["longitude"]), float(r["mag"]))
                )
    x = np.array(rows)
    assert (
        np.all(np.diff(x[:, 0]) >= 0)
        and len(x) + sum(counts[:2]) + counts[3] == book["rows"]
    )
    assert np.all((x[:, 3] >= 3) & (x[:, 3] < 4)) and np.isfinite(x).all()
    stats = {}
    for y in range(1990, 2027):
        lo, hi = x[:, 0].searchsorted([a.daynum(y), a.daynum(y + 1)])
        d = x[lo:hi]
        stats[y] = dict(
            rows=len(d),
            cells=len(np.unique(o.spatial.cell(d[:, 1], d[:, 2]))),
            large=int((d[:, 3] >= 3.5).sum()),
        )
    SAVE(
        OUT / "coverage.json",
        dict(
            records=len(x),
            rows=book["rows"],
            duplicates=counts[0],
            earlierID=counts[1],
            laterIDKept=counts[2],
            outsideQuery=counts[3],
            years=stats,
        ),
    )
    o.pack(TMP / "catalog.npz", x=x)
    print(
        "records", len(x), "duplicate/earlier M4/later M4/excluded", counts, flush=True
    )


def raw():
    with np.load(TMP / "catalog.npz") as g:
        return g["x"]


@cache
def centers():
    heights = np.repeat((2 * a.START + a.WIDTH) / N - 1, a.WIDTH)
    return o.spatial.xyz(np.rad2deg(np.arcsin(heights)), a.LONG)


@cache
def index():
    return cKDTree(centers())


def neighborhood(events):
    xyz = o.spatial.xyz(events[:, 1], events[:, 2])
    around = index().query_ball_point(xyz, 2 * np.sin(50 / RAD), return_sorted=True)
    lengths = np.fromiter((len(i) for i in around), dtype=int, count=len(around))
    if not len(lengths):
        return np.empty((0, 5))
    idx = np.concatenate(around).astype(int)
    ev = np.repeat(np.arange(len(xyz)), lengths)
    dist = 2 * RAD * np.arcsin(np.linalg.norm(centers()[idx] - xyz[ev], axis=1) * 0.5)
    weight = np.exp(-0.5 * (dist / 29) ** 2)
    mass = np.bincount(ev, weight, minlength=len(events))
    assert lengths.min() > 0 and dist.max() <= 100 + 1e-7
    power = 0.0015 * 10 ** (0.8 * (events[ev, 3] - 3.5)) * weight / mass[ev]
    return np.column_stack((events[ev, 0], idx, dist, events[ev, 3], power))


def coverage(x, y):
    hi = a.daynum(y) - 2
    early = x[(x[:, 0] < hi) & (x[:, 0] >= hi - 8 * 365.25)]
    ids = o.spatial.cell(early[:, 1], early[:, 2])
    hist = np.bincount(ids, minlength=N)
    _, near = index().query(centers(), k=9)
    return np.minimum(15, np.rint(np.log2(1 + hist[near].sum(1)))).astype(np.uint8)


def prepare(y):
    if y >= 2014 and not CHOICE.exists():
        raise ValueError("not locked")
    x = raw()
    last = a.ledger(1, y)[-1]["t"]
    block = x[(x[:, 0] >= a.daynum(y) - 35) & (x[:, 0] < last)]
    c = coverage(x, y)
    w = neighborhood(block)
    o.pack(TMP / f"near-{y}.npz", near=w, history=c)
    print(y, len(block), len(w), flush=True)


def window(data, t, s):
    lo = data[:, 0].searchsorted(t - 7)
    hi = data[:, 0].searchsorted(t)
    r = data[lo:hi]
    if s:
        r = r[t - r[:, 0] > np.where(r[:, 3] < 3.5, 1.0, 0.25)]
    return r


def encode(r, t, h, soon, hist):
    cells, inv, count = np.unique(
        r[:, 1].astype(np.int32), return_inverse=True, return_counts=True
    )
    age = t - r[:, 0]
    if not np.all((age > 0) & (age <= 7)):
        raise ValueError("nonhistorical trigger")

    def minimum(x):
        result = np.full(len(cells), np.inf)
        np.minimum.at(result, inv, x)
        return result

    load = np.bincount(inv, r[:, 4] * np.log1p(h / (age + 0.04)))
    if h not in DAYS:
        raise ValueError("unsupported horizon")
    inputs = [
        np.rint(4 * np.log1p(load / soon[cells])).clip(0, 32),
        np.rint(np.log2(soon[cells] / h)).clip(-22, 3) + 22,
        np.rint(np.log2(1 + 24 * minimum(age))).clip(0, 7),
        np.rint(minimum(r[:, 2]) / 20),
        np.floor((-minimum(-r[:, 3]) - 3) * 5 + 1e-8).clip(0, 4),
        np.rint(np.log2(count)).clip(0, 7),
        hist[cells],
        np.full(len(cells), DAYS.index(h)),
    ]
    code = np.ravel_multi_index(tuple(i.astype(int) for i in inputs), SIZES)
    return cells, code.astype(np.int32)


def decode(code):
    x = np.column_stack(np.unravel_index(code, SIZES)).astype(float)
    x[:, 0] /= 4
    x[:, 1] -= 22
    x[:, 7] = np.log2(np.asarray(DAYS)[x[:, 7].astype(int)])
    return x


def tape(y):
    with np.load(TMP / f"near-{y}.npz") as g:
        return g["near"], g["history"]


def old_layers(h, y):
    return o.previous.ratios(y), [o.c.old(h, y, s) for s in range(2)], o.c.curves(h, y)


def baseline(soon, t, s, h, layers):
    ratio, sources, theta = layers
    start = soon * o.c.factor(sources[s], t)
    q = o.c.p0(h, start, theta[s])
    p = q + q * (1 - q) * (ratio[:, 2] - 1)
    m = p + (start - q) * ratio[:, 5]
    return m, p, theta[s, 0]


def collapse(code, mean, n):
    keys, inv = np.unique(code, return_inverse=True)
    return dict(key=keys, m=np.bincount(inv, mean), n=np.bincount(inv, n))


def exposure(args):
    h, y = args
    if y >= 2014 and not CHOICE.exists():
        raise ValueError("not locked")
    near, hist = tape(y)
    layers = old_layers(h, y)
    parts = []
    for d, soon, _ in a.grids(h, y, False):
        t = d["t"]
        for s in (0, 1):
            i, code = encode(window(near, t, s), t, h, soon, hist)
            m, _, _ = baseline(soon, t, s, h, layers)
            n = a.actual(d)
            parts.append((code, m[i], n[i]))
    z = collapse(*(np.concatenate(i) for i in zip(*parts)))
    o.pack(TMP / f"fit-{h}-{y}.npz", **z)
    print("exposure", h, y, len(z["key"]), z["n"].sum(), flush=True)


if __name__ == "__main__":
    if sys.argv[1] == "catalog":
        catalog()
    else:
        years = PHASES[sys.argv[1]]
        if sys.argv[1] == "dev":
            years = (2008, *years)
        o.pool(prepare, years, 3)
        if sys.argv[1] != "extension":
            o.pool(exposure, [(h, y) for h in DAYS for y in years], 4)
