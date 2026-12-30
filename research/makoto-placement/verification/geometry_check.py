"""Direct spherical calculations for the placement audit. No spatial index or fitting."""

from datetime import datetime, timezone
from functools import cache
from pathlib import Path
from math import sin, pi, floor, cos, asin
import csv
import numpy as np

HERE = Path(__file__).resolve().parent
MAIN = HERE.parent
ROOT = MAIN.parents[1]
STUDY = ROOT / ".cache/makoto-placement/v1"
SIX = ROOT / ".cache/makoto-local/v1"
FILES = tuple(
    ROOT / f"data/{name}.csv" for name in ("history", "catalog", "confirm-2026")
) + (ROOT / ".cache/soon/small.csv",)
EARTH = 6371.0
D = pi / 180
N = 130392


def day(y, m=1, d=1):
    return datetime(y, m, d, tzinfo=timezone.utc).timestamp() / 86400.0


def require(ok, detail):
    if not ok:
        raise ValueError(detail)


def width(n):
    return [floor(2 * n * sin((k + 0.5) * pi / n) + 0.5) for k in range(n)]


W = width(320)
ENDS = np.cumsum(W)
require(ENDS[-1] == N, "grid size")


def home(lat, lon):
    frac = 0.5 + 0.5 * sin(lat * D)
    r = np.searchsorted(ENDS, min(N - 1, floor(N * frac)), side="right")
    return int(ENDS[r] - W[r] + floor(((lon + 180) % 360) * W[r] / 360))


@cache
def centers():
    coords = []
    i = 0
    for w in W:
        lat = asin((2 * i + w) / N - 1)
        coords.extend((lat, (k + 0.5) / w * 2 * pi - pi) for k in range(w))
        i += w
    return np.array(coords)


def relative(lat, lon, points, radius):
    """Latitude band pruning, haversine distance and forward azimuth."""
    la, lo = lat * D, lon * D
    guard = (radius + 0.01) / EARTH
    a, b = np.searchsorted(points[:, 0], [la - guard, la + guard])
    lat1 = points[a:b, 0]
    dlon = points[a:b, 1] - lo
    hav = (
        np.sin(0.5 * (lat1 - la)) ** 2
        + cos(la) * np.cos(lat1) * np.sin(0.5 * dlon) ** 2
    )
    d = 2 * EARTH * np.arcsin(np.minimum(1, np.sqrt(np.maximum(hav, 0))))
    use = d <= radius
    north = cos(la) * np.sin(lat1) - sin(la) * np.cos(lat1) * np.cos(dlon)
    east = np.sin(dlon) * np.cos(lat1)
    az = np.arctan2(east[use], north[use])
    return a + np.flatnonzero(use), d[use], az


def axis(lat, lon, history):
    """Covariance from weighted raw and first moments with the original tiny mean offset."""
    js, dist, az = relative(lat, lon, history, 150)
    if len(js) == 0:
        return 0.0, 0.0, 0.0
    quarter = history[js, 2].astype(int)
    weights = np.exp(-(dist**2) / (2 * 65**2)) / np.bincount(quarter)[quarter]
    w = weights.sum()
    corners = np.column_stack((dist * np.sin(az), dist * np.cos(az)))
    centroid = weights @ corners / (w + 1e-10)
    centered = corners - centroid
    moment = centered.T @ (centered * weights[:, None])
    scale = moment.trace() + 6 * 65**2
    return (moment[0, 0] - moment[1, 1]) / scale, 2 * moment[0, 1] / scale, w


def historical(full, t):
    end = t - 9
    rows = full[(full[:, 0] < end) & (full[:, 0] >= end - 4383)]
    coords = np.column_stack((rows[:, 1:3] * D, np.floor(rows[:, 0] / 91.3125)))
    return coords[coords[:, 0].argsort(kind="stable")]


def adjusted(row, t, s):
    when, lat, lon, mag = map(float, row)
    age = t - when
    if not (0 < age <= 7):
        return None
    if s and age < 2:
        mag += 0.2 if floor(when * 864000 + 0.5) % 2 == 0 else -0.2
        lat += 10 / (D * EARTH) * (1 if floor(when * 86400 + 0.5) % 2 == 0 else -1)
        lat = min(90, max(-90, lat))
        if mag < 4 or age <= (1 / 24 if mag >= 5 else 1.0):
            return None
    return when, lat, lon, mag


def edges(full, small, t, s):
    hist = historical(full, t)
    active = full[(full[:, 0] >= t - 7) & (full[:, 0] < t)]
    cs = centers()
    links = []
    for i, row in enumerate(active):
        origin = adjusted(row, t, s)
        if origin is None:
            continue
        when, lat, lon, mag = origin
        cell = home(lat, lon)
        u, v, n = axis(lat, lon, hist)
        js, d, az = relative(lat, lon, cs, 150)
        alignment = (v * np.sin(2 * az) - u * np.cos(2 * az)) * d**2 / (d**2 + 900)
        links.extend(
            (when, j, i, mag, r, int(j == cell), a, n)
            for j, r, a in zip(js, d, alignment, strict=True)
        )
    near = []
    for when, lat, lon, mag in small[(small[:, 0] >= t - 7) & (small[:, 0] < t)]:
        if s and t - when <= (0.25 if mag >= 3.5 else 1.0):
            continue
        js, d, _ = relative(lat, lon, cs, 100)
        near.extend(
            (when, j, mag, w)
            for j, w in zip(js, np.exp(-(d**2) / (2 * 32**2)), strict=True)
        )
    return np.array(links, dtype=float).reshape(-1, 8), np.array(
        near, dtype=float
    ).reshape(-1, 4)


@cache
def inputs():
    rows = []
    for path in FILES:
        with path.open() as f:
            for row in csv.DictReader(f):
                m = float(row["mag"])
                if m < 4:
                    continue
                when = (
                    datetime.fromisoformat(
                        row["time"].replace("Z", "+00:00")
                    ).timestamp()
                    / 86400
                )
                rows.append((when, float(row["latitude"]), float(row["longitude"]), m))
    x = np.asarray(sorted(rows))
    with np.load(SIX / "catalog.npz") as f:
        small = f["x"]
    for a in (x, small):
        require(
            day(1990) <= a[:, 0].min() <= a[:, 0].max() < day(2026, 12, 22),
            "Origin range",
        )
        require(np.isfinite(a).all(), "Invalid data")
    return x, small


def labels(x, t, h):
    obs = x[(x[:, 0] >= t) & (x[:, 0] < t + h) & (x[:, 3] >= 5)]
    return np.bincount([home(lat, lon) for _, lat, lon, _ in obs], minlength=N)


def error(x, y, tol=1e-8):
    require(np.shape(x) == np.shape(y), ("shape", np.shape(x), np.shape(y)))
    delta = np.abs(np.asarray(x, dtype=float) - np.asarray(y, dtype=float))
    v = float(np.max(delta, initial=0))
    require(
        v <= tol,
        ("peak error", v, tol, np.unravel_index(delta.argmax(), delta.shape))
        if delta.size
        else "empty",
    )
    return v


def geometry(y, s, primary):
    x, small = inputs()
    t = day(y)
    z, b = edges(x, small, t, s)
    # Remove the issue's target and everything beyond it in both catalogs.
    alt = edges(x[x[:, 0] < t], small[small[:, 0] < t], t, s)
    for a, c in ((z, alt[0]), (b, alt[1])):
        np.testing.assert_array_equal(a, c)
    with np.load(STUDY / f"links-{y}.npz") as f:
        ref, rsmall = primary.reported(f, t, s)
    np.testing.assert_array_equal(z[:, [0, 1, 2, 3, 5]], ref[:, [0, 1, 2, 3, 5]])
    np.testing.assert_array_equal(b[:, :3], rsmall[:, :3])
    stats = dict(
        links=len(z),
        smaller=len(b),
        origins=len(np.unique(z[:, 2])),
        centerDistance=error(z[:, 4], ref[:, 4], 1e-7),
        alignment=error(z[:, 6], ref[:, 6]),
        effectiveQuarters=error(z[:, 7], ref[:, 7]),
        weight=error(b[:, 3], rsmall[:, 3]),
    )
    return (z, b), (ref, rsmall), stats
