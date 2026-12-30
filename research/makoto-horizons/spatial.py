"""Build static recurrence features. Forecast labels never enter through this path."""

from datetime import date
import csv
import sys

import numpy as np
from scipy.spatial import cKDTree

from common import ROOT, a, CACHE, N, HISTORY, parallel, pack, years, LOCK

CATALOGS = [ROOT / f"data/{s}.csv" for s in ("history", "catalog", "confirm-2026")] + [
    ROOT / f".cache/soon/{s}.csv" for s in ("small", "old")
]
EPOCH = date(1970, 1, 1)
AXES = (
    "steady log daily rate",
    "narrow vs broad smoothed density",
    "exact vs narrow density",
    "broad vs steady density",
    "occupied quarters vs reports",
    "occupied quarters vs expectation",
    "occupied periods with M5+ vs all periods",
    "annual persistence",
    "M4.5–4.7 fraction",
    "M4.8–4.9 versus M5+",
    "M5.5+ fraction",
    "local vs wider magnitude mix",
    "deep share",
    "very shallow share",
    "pinned depth share",
    "depth variability",
    "earlier catalog vs modern",
    "last four years vs longer",
    "last year vs four",
    "change in small-event share",
)
GROUPS = (
    (0, 1, 2, 3),
    (0, 4, 5, 7),
    (0, 6, 8, 9),
    (0, 10, 11, 12),
    (0, 13, 14, 15),
    (0, 16, 17, 18),
    (1, 7, 12, 16),
    (5, 8, 17, 19),
)
RADIUS = 6371.0


def xyz(lat, lon):
    phi = np.deg2rad(lat)
    theta = np.deg2rad(lon)
    return np.column_stack(
        (np.cos(phi) * np.cos(theta), np.cos(phi) * np.sin(theta), np.sin(phi))
    )


def cell(lat, lon):
    u = np.floor(N * (1 + np.sin(np.deg2rad(lat))) / 2).astype(int).clip(0, N - 1)
    k = a.START.searchsorted(u, side="right") - 1
    return a.START[k] + np.floor((lon + 180) % 360 * a.WIDTH[k] / 360).astype(int)


def earlier(y):
    end = a.daynum(y) - 2
    rows = []
    for path in CATALOGS:
        with path.open() as f:
            for row in csv.DictReader(f):
                t = (date.fromisoformat(row["time"][:10]) - EPOCH).days
                if t >= end:
                    continue
                rows.append(
                    (
                        t,
                        float(row["latitude"]),
                        float(row["longitude"]),
                        float(row["mag"]),
                        float(row["depth"]),
                    )
                )
    return np.array(rows).T


def depth_ok(d):
    return (
        np.isfinite(d)
        & ~np.isin(d, [5.0, 10.0, 33.0, 35.0])
        & ~((d >= 100) & (d % 50 == 0))
    )


def spatial_mass(lat, lon, flags):
    heights = np.repeat((2.0 * a.START + a.WIDTH) / N - 1, a.WIDTH)
    tree = cKDTree(xyz(np.rad2deg(np.arcsin(heights)), a.LONG))
    narrow, broad = (np.zeros((N, len(flags))) for _ in range(2))
    for j in range(0, len(lat), 8192):
        sl = slice(j, j + 8192)
        dist, indices = tree.query(xyz(lat[sl], lon[sl]), k=48)
        km = 2 * RADIUS * np.arcsin(0.5 * dist)
        for target, width in ((narrow, 26.0), (broad, 76.0)):
            weight = np.exp(-0.5 * (km / width) ** 2)
            weight /= weight.sum(axis=1, keepdims=True)
            for i, flag in enumerate(flags):
                target[:, i] += np.bincount(
                    indices.ravel(),
                    weights=(weight * flag[sl, None]).ravel(),
                    minlength=N,
                )
    for t in (narrow, broad):
        np.testing.assert_allclose(
            t.sum(0), np.sum(flags, axis=1), atol=1e-5, rtol=1e-10
        )
    return narrow.T, broad.T


def prepare(y):
    if y >= 2014 and not LOCK.exists():
        raise ValueError("Choice required")
    t, lat, lon, mag, d = earlier(y)
    assert t.max() < a.daynum(y) - 2 and np.all(np.isfinite(mag))
    post = t >= a.daynum(1990)
    big = mag >= 5
    yrs = y - 1990
    i = cell(lat, lon)
    free = post & depth_ok(d)
    recent = t >= a.daynum(y - 4)
    last = t >= a.daynum(y - 1)
    depth = np.where(free, d, 0).clip(0, 700)
    flags = (
        post,
        post & big,
        post & (mag >= 4.5) & (mag < 4.8),
        post & (mag >= 4.8) & ~big,
        post & (mag >= 5.5),
        free,
        free & (d >= 70),
        free & (d < 20),
        depth,
        depth**2,
        ~post,
        recent,
        last,
        recent & big,
    )
    (
        (
            alln,
            bn,
            medium,
            near,
            large,
            usable,
            deep,
            shallow,
            dep,
            sq,
            older,
            new,
            latest,
            bnew,
        ),
        (wide, bw, *_),
    ) = spatial_mass(lat, lon, flags)
    count = np.bincount(i[post], minlength=N)

    def occupied(mask, span):
        key = np.unique(i[mask] + N * np.floor(t[mask] / span).astype(np.int64))
        return np.bincount(key % N, minlength=N)

    quarter = occupied(post, 91.3125)
    large_q = occupied(post & big, 91.3125)
    annual = occupied(post, 365.25)
    rate = a.table("background", 1, y)["x"][:, 0].astype(float)
    steady = np.exp(rate) * 365.25 * yrs

    def ratio(u, v, k=1.0):
        return np.log((u + k) / (v + k))

    mix = ratio(bn, alln / 6, 2) - ratio(bw, wide / 6, 2)
    sigma = np.sqrt(
        np.maximum(
            0, sq / np.maximum(usable, 0.01) - (dep / np.maximum(usable, 0.01)) ** 2
        )
    )
    matrix = np.column_stack(
        (
            rate,
            ratio(alln, wide),
            ratio(count, alln, 2),
            ratio(wide, steady * 6, 4),
            ratio(quarter, count, 2),
            ratio(quarter, steady * 5, 2),
            ratio(large_q, quarter / 5, 2),
            ratio(annual, yrs, 1),
            ratio(medium, alln / 5, 2),
            ratio(near, bn, 2),
            ratio(large, bn / 3, 1),
            mix,
            (deep + 1) / (usable + 4),
            (shallow + 1) / (usable + 4),
            (alln - usable + 1) / (alln + 4),
            np.log1p(sigma) * usable / (usable + 3),
            ratio(older, bn * 17 / yrs, 2),
            ratio(new, alln * 4 / yrs, 2),
            ratio(latest, new / 4, 2),
            ratio(new - bnew, (alln - bn) * 4 / yrs, 3) - ratio(bnew, bn * 4 / yrs, 1),
        )
    )
    assert matrix.shape == (N, len(AXES)) and np.all(np.isfinite(matrix))
    pack(CACHE / f"spatial-{y}.npz", x=matrix.astype("f4"), last=int(t.max()))
    print("spatial", y, len(t), int(t.max()), flush=True)


if __name__ == "__main__":
    phase = sys.argv[1]
    parallel(prepare, (HISTORY if phase == "dev" else ()) + years(phase), 3)
