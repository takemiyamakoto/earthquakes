"""What was known about a place when a report arrived there.

The record of earlier sequences follows ../makoto-aftershocks/src/table.rs. All
inputs but size and own depth read only earthquakes before the report's UTC day.
"""

import csv
import subprocess
import sys
from functools import cache
from pathlib import Path

import numpy as np
from scipy.spatial import cKDTree

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
OUT = HERE / "results"
TMP = ROOT / ".cache/makoto-yield/v1"
sys.path.insert(0, str(ROOT / "research/makoto-refresh"))
import events as ev  # noqa: E402

# Earlier studies put their own folders first, and one of them has a run.py too.
sys.path.insert(0, str(HERE))

NAMES = (
    "size",
    "own depth",
    "typical depth",
    "on a slab",
    "crust thickness",
    "local share of M5.3+",
    "record within 300 km",
    "record 300 to 2,500 km",
)
GROUPS = dict(depth=(1, 2), slab=(3,), crust=(4,), mix=(5,), record=(6, 7))
WEEK, YEAR = 7.0, 365.0
FIXED = (0, 5, 10, 15, 33, 35)
R = 6371.0


@cache
def quakes():
    """Time, latitude, longitude, depth and magnitude of M4.8+ since 1973."""
    rows = []
    for path in (ROOT / ".cache/soon/old.csv", *ev.CATALOGS[:3]):
        with path.open() as f:
            for r in csv.DictReader(f):
                if float(r["mag"]) >= 4.8 - 1e-9:
                    at = ev.datetime.fromisoformat(r["time"].replace("Z", "+00:00")) - ev.EPOCH
                    v = (r["latitude"], r["longitude"], r["depth"] or 10, r["mag"])
                    rows.append((at.total_seconds() / 86400, *map(float, v)))
    x = np.array(sorted(rows))
    x[:, 3] = np.maximum(x[:, 3], 0)
    assert x[-1, 0] < ev.a.daynum(2026, 12, 22)
    return x


def length(m):
    return 10 ** (0.59 * m - 2.44)


def wait(m):
    """Days until M4.8 counts are taken as complete."""
    if m <= 7:
        return 1 / 24
    return (1 + 22 * (m - 7) if m <= 7.5 else min(12 + 24 * (m - 7.5), 24)) / 24


def omori(lo, hi):
    return max(((lo + 0.01) ** -0.1 - (hi + 0.01) ** -0.1) / 0.1, 0)


def chord(km):
    return 2 * np.sin(np.asarray(km) / (2 * R))


def parents(q):
    """Main shocks of M6+ since 1990 with the count and the expected count of their
    first week. Columns: time, latitude, longitude, depth, count, expected."""
    p = ev.xyz(q[:, 1], q[:, 2])
    tree = cKDTree(p)
    big = np.flatnonzero(q[:, 4] >= 6 - 1e-9)
    # Every pair in which the second shock falls in the zone of the first.
    zone = {}
    for i, near in zip(big, tree.query_ball_point(p[big], chord(30 + length(q[big, 4])))):
        near = np.sort(near)
        deep = np.abs(q[near, 3] - q[i, 3]) <= max(length(q[i, 4]), 60)
        zone[i] = near[deep]
    led = set()
    for i in big:
        k = zone[i][zone[i] > i]
        k = k[(q[k, 0] - q[i, 0] <= YEAR) & (q[k, 4] <= q[i, 4])]
        led.update(k.tolist())
    out, start = [], ev.a.daynum(1973)
    for i in big:
        t, m = q[i, 0], q[i, 4]
        if i in led or t < ev.a.daynum(1990):
            continue
        k = zone[i]
        old = k[(k < i) & (q[k, 0] < t - YEAR)]
        months = len(np.unique(((q[old, 0] - start) / 30).astype(int)))
        ground = (months + 0.5) / (t - YEAR - start)
        k = k[(k > i) & (q[k, 0] <= t + WEEK)]
        last, stop = WEEK, np.flatnonzero(q[k, 4] >= m)
        if len(stop):
            last, k = q[k[stop[0]], 0] - t, k[: stop[0] + 1]
        first = wait(m)
        n = np.count_nonzero(q[k, 0] - t > first)
        share = omori(first, max(last, first)) / omori(wait(6), WEEK)
        seen = max(n - ground * max(last - first, 0), 0)
        out.append((t, *q[i, 1:4], seen, 0.8 * 10 ** (0.9 * (m - 6)) * share, n))
    return np.array(out)


def record(p, lat, lon, z, day, lo, hi, age=0.0):
    """Log of the count over the expected count of earlier sequences nearby."""
    out = np.empty(len(lat))
    a, b = ev.xyz(lat, lon), ev.xyz(p[:, 1], p[:, 2])
    near, far = np.cos(np.array([lo, hi]) / R)
    for i in range(0, len(lat), 2000):
        s = slice(i, i + 2000)
        dot = a[s] @ b.T
        use = (dot > far) & (np.abs(z[s, None] - p[:, 3]) < 100)
        if lo:
            use &= dot <= near
        use &= p[:, 0] + max(WEEK, age) < day[s, None]
        out[s] = np.log((use @ p[:, 4] + 1) / (use @ p[:, 5] + 1))
    return out


@cache
def slabs():
    with (ROOT / "data/reference/slab2.csv").open() as f:
        v = np.array([(r["latitude"], r["longitude"]) for r in csv.DictReader(f)], float)
    k = np.floor(v * 5 + 0.5).astype(int)
    return np.unique(k[:, 0] * 10000 + k[:, 1])


@cache
def crust():
    path = ROOT / ".cache/sources/crust1/depthtomoho.xyz.zip"
    v = np.fromstring(subprocess.check_output(["unzip", "-p", path]), sep=" ").reshape(-1, 3)
    out = np.full((180, 360), np.nan)
    out[np.floor(v[:, 1]).astype(int) + 90, np.floor(v[:, 0]).astype(int) + 180] = -v[:, 2]
    assert np.isfinite(out).all()
    return out


def inputs(t, q, p):
    """Eight inputs of each report, and the record from sequences over a year old."""
    day = np.floor(t[:, 0])
    lat, lon, z = t[:, 1], t[:, 2], np.maximum(np.nan_to_num(t[:, 3], nan=10.0), 0)
    until = np.searchsorted(q[:, 0], day)
    tree = cKDTree(ev.xyz(q[:, 1], q[:, 2]))
    here = ev.xyz(lat, lon)
    solved = ~np.isin(q[:, 3], FIXED)
    typical, mix = z.copy(), np.empty(len(t))
    near = chord(100)
    for i in range(0, len(t), 4000):
        for j, k in enumerate(tree.query_ball_point(here[i : i + 4000], chord(200)), i):
            k = np.asarray(k, int)
            k = k[k < until[j]]
            close = k[((tree.data[k] - here[j]) ** 2).sum(1) <= near**2]
            close = close[solved[close]]
            if len(close):
                typical[j] = np.sort(q[close, 3])[len(close) // 2]
            k = k[np.abs(q[k, 3] - z[j]) <= 100]
            large = np.count_nonzero(q[k, 4] >= 5.3 - 1e-9)
            mix[j] = np.log((large + 3) / (len(k) * 10**-0.5 + 3))
    own = np.where(np.isin(z, FIXED), typical, z)
    key = np.floor(np.column_stack((lat, lon)) * 5 + 0.5).astype(int)
    key[:, 1] = np.where(key[:, 1] >= 900, key[:, 1] - 1800, key[:, 1])
    moho = crust()[
        np.clip(np.floor(lat).astype(int), -90, 89) + 90,
        np.floor((lon + 180) % 360).astype(int),
    ]
    args = (p, lat, lon, z, day)
    x = np.column_stack((
        t[:, 4] - 5,
        np.log1p(own / 10),
        np.log1p(typical / 10),
        np.isin(key[:, 0] * 10000 + key[:, 1], slabs()),
        moho / 10,
        mix,
        record(*args, 0, 300),
        record(*args, 300, 2500),
    ))
    old = np.column_stack((record(*args, 0, 300, YEAR), record(*args, 300, 2500, YEAR)))
    return x, old


def path(y, mode):
    return TMP / f"inputs-{mode}-{y}.npz"


def load(y, mode):
    with np.load(path(y, mode)) as z:
        return z["x"], z["old"]


if __name__ == "__main__":
    q, y = quakes(), int(sys.argv[1])
    p = parents(q)
    for mode in ev.MODES:
        x, old = inputs(ev.block(y)[f"{mode}_trig"], q, p)
        assert np.isfinite(x).all() and np.isfinite(old).all()
        ev.write(path(y, mode), x=x, old=old)
        print(y, mode, len(x), "reports", len(p), "parents", x.mean(0).round(2), flush=True)
