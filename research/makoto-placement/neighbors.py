"""Past-only source assignment and tangent-plane geometry on a sphere."""

import csv
from datetime import datetime
from functools import cache
import numpy as np
from scipy.spatial import cKDTree
from origins import TMP, ROOT, a, t, N

R = 6371.0
SP = t.o.spatial
FILES = SP.CATALOGS[:4]
SMALL = ROOT / ".cache/makoto-local/v1/catalog.npz"
EPOCH = datetime.fromisoformat("1970-01-01T00:00:00+00:00")
NAMES = (
    "horizon",
    "size",
    "age",
    "radius",
    "cell",
    "distance scale",
    "prior",
    "surprise",
    "competing",
    "integrated",
    "alignment",
    "M3",
    "share",
    "persistence",
)


def catalog():
    data = []
    for path in FILES:
        with path.open() as src:
            for r in csv.DictReader(src):
                magnitude = float(r["mag"])
                if magnitude >= 4:
                    dt = datetime.fromisoformat(r["time"].replace("Z", "+00:00"))
                    data.append(
                        (
                            (dt - EPOCH).total_seconds() / 86400,
                            float(r["latitude"]),
                            float(r["longitude"]),
                            magnitude,
                        )
                    )
    x = np.array(sorted(data))
    assert x[:, 0].min() >= a.daynum(1990) and x[:, 0].max() < a.daynum(2026, 12, 22)
    assert np.isfinite(x).all()
    t.c.pack(TMP / "origins.npz", x=x)
    print("M4+", len(x), flush=True)


@cache
def centers():
    y = np.repeat((2 * a.START + a.WIDTH) / N - 1, a.WIDTH)
    return SP.xyz(np.rad2deg(np.arcsin(y)), a.LONG)


@cache
def index():
    return cKDTree(centers())


def links(src, tree, radius):
    groups = tree.query_ball_point(
        src, 2 * np.sin(radius / (2 * R)), return_sorted=True
    )
    size = np.fromiter(map(len, groups), dtype=np.int32, count=len(src))
    if not size.sum():
        return np.empty(0, int), np.empty(0, int)
    return np.repeat(np.arange(len(src)), size), np.concatenate(groups).astype(int)


def tangents(points, other, i, j):
    # Azimuthal equidistant coordinates at each source, including the seam.
    beta = np.deg2rad(points[:, 2])
    east = np.column_stack((-np.sin(beta), np.cos(beta), np.zeros(len(beta))))
    origin = SP.xyz(points[:, 1], points[:, 2])
    north = np.cross(origin, east)
    xy = other[j] - origin[i]
    distance = np.linalg.norm(xy, axis=1)
    angle = 2 * np.arcsin(np.minimum(1, distance * 0.5))
    scale = R / np.sinc(angle / np.pi)
    u = scale * np.einsum("ij,ij->i", xy, east[i])
    v = scale * np.einsum("ij,ij->i", xy, north[i])
    return u, v, angle * R


def orientations(points, tree, quarters):
    xyz = SP.xyz(points[:, 1], points[:, 2])
    i, j = links(xyz, tree, 150)
    u, v, r = tangents(points, tree.data, i, j)

    def total(z):
        return np.bincount(i, z, minlength=len(points))

    # One unit at most per occupied quarter, independent of local report count.
    g = i * 65536 + quarters[j]
    _, inv, count = np.unique(g, return_inverse=True, return_counts=True)
    w = np.exp(-0.5 * (r / 65) ** 2) / count[inv]
    n = total(w)
    dx = u - (total(w * u) / (n + 1e-10))[i]
    dy = v - (total(w * v) / (n + 1e-10))[i]
    trace = total(w * (dx * dx + dy * dy)) + 6 * 65**2
    return np.column_stack(
        (total(w * (dx * dx - dy * dy)) / trace, total(2 * w * dx * dy) / trace, n)
    )


def sources_for(y, data):
    cutoff = a.daynum(y) - 9
    return data[(data[:, 0] >= cutoff - 12 * 365.25) & (data[:, 0] < cutoff)]


def provisional(points):
    x = points.copy()

    def sign(v):
        return 1 - 2 * (np.floor(v + 0.5).astype(np.int64) % 2)

    x[:, 1] = np.clip(x[:, 1] + np.rad2deg(10 / R) * sign(x[:, 0] * 86400), -90, 90)
    x[:, 3] += 0.2 * sign(x[:, 0] * 864000)
    return x


def geometry(points, tree, q):
    groups = []
    for start in range(0, len(points), 512):
        piece = points[start : start + 512]
        axis = orientations(piece, tree, q)
        xyz = SP.xyz(piece[:, 1], piece[:, 2])
        i, j = links(xyz, index(), 150)
        u, v, d = tangents(piece, centers(), i, j)
        xx, xy, n = axis[i].T
        align = ((u * u - v * v) * xx + 2 * u * v * xy) / (d * d + 30**2)
        home = SP.cell(piece[:, 1], piece[:, 2])
        groups.append(
            np.column_stack(
                (piece[i, 0], j, i + start, piece[i, 3], d, j == home[i], align, n)
            )
        )
    return np.vstack(groups)


def build(y):
    with np.load(TMP / "origins.npz") as z:
        data = z["x"]
    old = sources_for(y, data)
    tree = cKDTree(SP.xyz(old[:, 1], old[:, 2]))
    quarter = np.floor(old[:, 0] / 91.3125).astype(int)
    points = data[
        (data[:, 0] >= a.daynum(y) - 7) & (data[:, 0] < a.ledger(1, y)[-1]["t"])
    ]
    x = geometry(points, tree, quarter)
    z = geometry(provisional(points), tree, quarter)
    with np.load(SMALL) as store:
        r = store["x"]
    r = r[(r[:, 0] >= a.daynum(y) - 7) & (r[:, 0] < a.ledger(1, y)[-1]["t"])]
    xyz = SP.xyz(r[:, 1], r[:, 2])
    i, j = links(xyz, index(), 100)
    _, _, d = tangents(r, centers(), i, j)
    small = np.column_stack((r[i, 0], j, r[i, 3], np.exp(-0.5 * (d / 32) ** 2)))
    t.c.pack(TMP / f"links-{y}.npz", revised=x, provisional=z, small=small)
    print("links", y, len(old), len(points), len(x), len(small), flush=True)


def subset(table, lo, hi):
    i, j = table[:, 0].searchsorted((lo, hi))
    return table[i:j]


def reported(table, day, s):
    original = table["revised"]
    small = subset(table["small"], day - 7, day)
    if s == 0:
        return subset(original, day - 7, day), small
    edge = np.nextafter(float(day - 2), np.inf)
    early = subset(original, day - 7, edge)
    z = subset(table["provisional"], edge, day)
    good = (z[:, 3] >= 4) & (day - z[:, 0] > np.where(z[:, 3] >= 5, 1 / 24, 1))
    fresh = small[day - small[:, 0] > np.where(small[:, 2] >= 3.5, 0.25, 1)]
    return np.vstack((early, z[good])), fresh


if __name__ == "__main__":
    catalog()
    t.c.parallel(build, tuple(range(2012, 2027, 2)), 3)
