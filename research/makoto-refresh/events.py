"""Hourly bins, reports with the time each could be used, and cell geometry.

Archived midnight grids are read through the earlier studies' loaders and never
written. Everything derived goes to .cache/makoto-refresh/v1.
"""

import csv
import sys
from datetime import datetime
from functools import cache
from pathlib import Path

import numpy as np
from scipy.spatial import cKDTree

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
OUT = HERE / "results"
TMP = ROOT / ".cache/makoto-refresh/v1"
FIRST = ROOT / "research/makoto-first"
sys.path[:0] = [str(FIRST / "adaptive"), str(FIRST)]
import observations as o  # noqa: E402
import records  # noqa: E402

sys.path.insert(0, str(HERE))
a = o.a
N, REGION, NR = a.N, records.REGION, records.NR
MODES = ("prompt", "ideal")
BLOCKS = tuple(range(2000, 2028, 2))
HOURS = 24
R = 6371.0
AREA = 4 * np.pi * R * R / N
EPOCH = datetime.fromisoformat("1970-01-01T00:00:00+00:00")
CATALOGS = [
    ROOT / "data/history.csv",
    ROOT / "data/catalog.csv",
    ROOT / "data/confirm-2026.csv",
    ROOT / ".cache/soon/small.csv",
]
WEEK = 7.0
NEAR = 150.0


def write(path, **arrays):
    path.parent.mkdir(parents=True, exist_ok=True)
    part = path.with_suffix(".part.npz")
    np.savez(part, **arrays)
    part.replace(path)


@cache
def catalog():
    """Time in days, latitude, longitude, depth and magnitude of M4+ reports."""
    rows = []
    for path in CATALOGS:
        with path.open() as f:
            for r in csv.DictReader(f):
                if float(r["mag"]) >= 4:
                    at = datetime.fromisoformat(r["time"].replace("Z", "+00:00")) - EPOCH
                    v = (r["latitude"], r["longitude"], r["depth"] or "nan", r["mag"])
                    rows.append((at.total_seconds() / 86400, *map(float, v)))
    x = np.array(sorted(rows))
    assert x[0, 0] >= a.daynum(1990) and x[-1, 0] < a.daynum(2026, 12, 22)
    return x


def cell(lat, lon):
    """The earlier studies' cell of an epicenter."""
    up = (N * (1 + np.sin(np.deg2rad(lat))) / 2).astype(int)
    k = a.START.searchsorted(up, side="right") - 1
    east = ((lon + 180) % 360 * a.WIDTH[k] / 360).astype(int)
    return a.START[k] + np.minimum(a.WIDTH[k] - 1, east)


def xyz(lat, lon):
    b, c = np.deg2rad(lat), np.deg2rad(lon)
    return np.column_stack((np.cos(b) * np.cos(c), np.cos(b) * np.sin(c), np.sin(b)))


@cache
def cells():
    """Center latitude and longitude and half sizes in km of every cell."""
    sin = np.repeat((2 * a.START + a.WIDTH) / N - 1, a.WIDTH)
    half = np.pi * R * np.sqrt(1 - sin**2) / np.repeat(a.WIDTH, a.WIDTH)
    return np.rad2deg(np.arcsin(sin)), np.asarray(a.LONG), half, AREA / (4 * half)


@cache
def tree():
    lat, lon, *_ = cells()
    return cKDTree(xyz(lat, lon))


def offsets(lat, lon, ids):
    """Cell corners around epicenters on an area-preserving local plane, in km."""
    clat, clon, wide, high = (v[ids] for v in cells())
    cos = np.cos(np.deg2rad(clat))
    x = R * cos * np.deg2rad((lon - clon + 180) % 360 - 180)
    y = R * (np.sin(np.deg2rad(lat)) - np.sin(np.deg2rad(clat))) / cos
    return np.column_stack((x - wide, x + wide, y - high, y + high))


def mass(box, s2):
    """Share of a Cauchy density with squared scale s2 that falls in each box."""
    s = np.sqrt(s2)

    def corner(x, y):
        return np.arctan(x * y / (s * np.sqrt(s2 + x * x + y * y)))

    x0, x1, y0, y1 = box.T
    all4 = corner(x1, y1) - corner(x0, y1) - corner(x1, y0) + corner(x0, y0)
    return all4 / (2 * np.pi)


def reach(mag):
    """Kilometers within which a report may change the forecast."""
    return np.minimum(800.0, 100 + 2 * 10 ** (mag / 2 - 1.8))


def nearby(lat, lon, km):
    """Pairs of (epicenter, cell) with centers within km."""
    if not len(lat):
        return np.empty(0, int), np.empty(0, int)
    chord = 2 * np.sin(np.asarray(km) / (2 * R))
    found = tree().query_ball_point(xyz(lat, lon), chord, return_sorted=True)
    size = np.fromiter(map(len, found), int, len(found))
    flat = np.concatenate([np.asarray(v, int) for v in found])
    return np.repeat(np.arange(len(lat)), size), flat


def reports(mode):
    """Rows of time, lat, lon, depth, magnitude, and when each may be used."""
    x = catalog()
    if mode == "ideal":
        return np.column_stack((x, x[:, 0]))
    x = x.copy()

    def sign(v):
        return np.where(np.floor(v + 0.5).astype(np.int64) % 2 == 0, 1, -1)

    north = np.rad2deg(10 / R) * sign(x[:, 0] * 86400)
    x[:, 1] = np.clip(x[:, 1] + north, -90, 90)
    x[:, 4] += 0.2 * sign(x[:, 0] * 864000)
    x = x[x[:, 4] >= 5 - 1e-9]
    return np.column_stack((x, x[:, 0] + 1 / 24))


def first_hour(use, day, every=1):
    """First hourly bin whose forecast may read a report.

    The report must come strictly before the bin, or one stamped on the hour
    could inform its own hour.
    """
    step = np.floor((use - day) * HOURS / every + 1e-6) + 1
    return (step * every).astype(int)


def shapes(day, ids, w=None):
    """Hourly Omori weights at some cells from the week before midnight.

    Returns their daily total and the 24 hourly parts. Constants are those of the
    earlier activity feature (residual/TRIGGERS.md), not fitted here.
    """
    x = catalog()
    lo, hi = np.searchsorted(x[:, 0], [day - WEEK, day])
    x = x[lo:hi]
    i, c = nearby(x[:, 1], x[:, 2], NEAR)
    where = np.full(N, -1)
    where[ids] = np.arange(len(ids))
    keep = where[c] >= 0
    i, c = i[keep], c[keep]
    age = day - x[:, 0]
    s2 = 64 + (0.5 * 10 ** (x[:, 4] / 2 - 1.8)) ** 2
    weight = 10 ** (0.75 * (x[i, 4] - 5)) * mass(offsets(x[i, 1], x[i, 2], c), s2[i])
    edges = np.log(age[:, None] + 0.02 + np.arange(HOURS + 1) / HOURS)
    part = np.diff(edges, axis=1)[i] * weight[:, None]
    out = np.zeros((len(ids), HOURS))
    np.add.at(out, where[c], part)
    return out.sum(1), out


def build(y):
    """Everything one two-year block needs, apart from fitted parameters."""
    x = catalog()
    start, end = a.daynum(y), min(a.daynum(y + 2), a.daynum(2026, 12, 22))
    truth = x[(x[:, 0] >= start) & (x[:, 0] < end) & (x[:, 4] >= 5)]
    e_day = np.floor(truth[:, 0]).astype(int)
    e_cell = cell(truth[:, 1], truth[:, 2])
    e_hour = np.floor((truth[:, 0] - e_day) * HOURS).astype(int)
    trig, pairs = {}, {}
    for mode in MODES:
        v = reports(mode)
        v = v[(v[:, 0] >= start) & (v[:, 0] < end)]
        i, c = nearby(v[:, 1], v[:, 2], reach(v[:, 4]))
        trig[mode] = v
        pairs[mode] = np.column_stack((i, c))
    day_of = {m: np.floor(trig[m][:, 0]).astype(int) for m in MODES}
    keys = [e_day.astype(np.int64) * N + e_cell]
    keys += [day_of[m][pairs[m][:, 0]].astype(np.int64) * N + pairs[m][:, 1] for m in MODES]
    spots = np.unique(np.concatenate(keys))
    s_day, s_cell = spots // N, spots % N
    base = np.empty(len(spots))
    total = np.empty(len(spots))
    hours = np.empty((len(spots), HOURS), np.float32)
    days = a.ledger(1, y)
    region = np.empty((len(days), NR))
    for j, (d, m) in enumerate(records.source(1, y)):
        lo, hi = np.searchsorted(s_day, [d["t"], d["t"] + 1])
        ids = s_cell[lo:hi]
        base[lo:hi] = m[ids]
        total[lo:hi], hours[lo:hi] = shapes(d["t"], ids)
        region[j] = np.bincount(REGION, m, minlength=NR)
        mine = np.bincount(e_cell[e_day == d["t"]], minlength=N)
        np.testing.assert_array_equal(mine, a.actual(d))
    out = dict(
        days=np.array([d["t"] for d in days]),
        region=region,
        spots=spots,
        base=base,
        total=total,
        hours=hours,
        event=np.searchsorted(spots, keys[0]),
        e_time=truth[:, 0],
        e_mag=truth[:, 4],
        e_hour=e_hour,
    )
    for k, m in enumerate(MODES):
        out[f"{m}_trig"] = trig[m]
        out[f"{m}_i"] = pairs[m][:, 0]
        out[f"{m}_spot"] = np.searchsorted(spots, keys[k + 1])
    write(TMP / f"block-{y}.npz", **out)
    sizes = {m: (len(trig[m]), len(pairs[m])) for m in MODES}
    print(y, len(days), "days", len(truth), "events", len(spots), "spots", sizes, flush=True)


@cache
def block(y):
    with np.load(TMP / f"block-{y}.npz") as z:
        return {k: z[k] for k in z.files}


if __name__ == "__main__":
    build(int(sys.argv[1]))
