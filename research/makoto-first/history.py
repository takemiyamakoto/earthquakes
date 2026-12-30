"""Pre-block spatial memory using only earlier catalogs and forecast errors."""

import sys
import numpy as np
from scipy.spatial import cKDTree

from observations import (
    a,
    c,
    spatial,
    CACHE,
    N,
    pack,
    previous,
    pool,
    years,
    HISTORY,
    LOCK,
)

# Base metadata and new residuals, followed by four activity ratios.
FIELDS = [
    "log steady daily rate",
    "narrow / broad density",
    "earlier / modern",
    "deep share",
    "pinned depth share",
    "magnitude mix",
    "past four years",
    "monthly occupancy / events",
    "past M5 occupancy / smaller occupancy",
    "recent M4.5 occupancy",
    "fraction of large events",
    "annual persistence",
    "cell first deviation",
    "cell extra deviation",
    "local first deviation",
    "local extra deviation",
    "regional first deviation",
    "regional extra deviation",
    "local monthly persistence",
    "local magnitude mix",
    "local large share",
    "local relative increase",
    "elevated",
]
GROUPS = [
    (22, 0, 1, 2),
    (22, 0, 3, 4),
    (22, 5, 6, 10),
    (22, 7, 8, 11),
    (22, 12, 13, 0),
    (22, 14, 15, 3),
    (22, 16, 17, 6),
    (22, 9, 18, 21),
    (22, 19, 20, 3),
    (8, 10, 14, 16),
]


def memory(y):
    all_mass = np.zeros((N, 4))
    for b in range(2004, y, 2):
        assert max(a.ledger(h, b)[-1]["ends"] for h in c.DAYS) <= a.daynum(y)
        with np.load(c.CACHE / f"mass-{b}.npz") as d:
            all_mass += d["mass"]
    return all_mass


def geometry():
    heights = np.repeat((2.0 * a.START + a.WIDTH) / N - 1, a.WIDTH)
    return spatial.xyz(np.rad2deg(np.arcsin(heights)), a.LONG)


def smooth(x, centers, width, k):
    # Weighted neighborhoods centered at each cell. Exclude the central cell.
    tree = cKDTree(centers)
    rows = []
    for start in range(0, len(x), 4096):
        d, ix = tree.query(centers[start : start + 4096], k=k + 1)
        km = 2 * 6371 * np.arcsin(np.clip(d[:, 1:] / 2, 0, 1))
        w = np.exp(-0.5 * (km / width) ** 2)
        rows.append(np.einsum("ij,ijk->ik", w, x[ix[:, 1:]]))
    return np.vstack(rows)


def census(y, catalog):
    t, lat, lon, mag, _ = catalog
    assert np.all(t < a.daynum(y) - 2)
    valid = (t >= a.daynum(1995)) & (mag >= 4.5)
    cell = spatial.cell(lat[valid], lon[valid])
    months = (t[valid] // 30).astype(int)
    mag = mag[valid]

    def monthly(z):
        idx = np.unique(months[z] * N + cell[z])
        return np.bincount(idx % N, minlength=N)

    def hits(z):
        return np.bincount(cell[z], minlength=N)

    return np.column_stack(
        (
            hits(mag >= 4.5),
            monthly(mag >= 4.5),
            monthly(mag >= 5),
            monthly(t[valid] >= a.daynum(y - 3)),
            hits(mag >= 5.5),
            hits(mag >= 5),
        )
    ).astype(float)


def features(y, catalog):
    old = previous.load(y)
    mass = memory(y)
    small = census(y, catalog)
    loc = geometry()
    close = smooth(np.column_stack((mass, small)), loc, 68, 52)
    wide = smooth(mass, loc, 220, 300)

    def lr(x, y, b):
        return np.log((x + b) / (y + b))

    def deviation(x, b):
        return [lr(x[:, j + 2], x[:, j], b) for j in (0, 1)]

    def density(d, b):
        n, active, big, new, large, above = d.T
        return [
            lr(active, n, b),
            lr(big, active / 3, b),
            lr(new, active * 3 / (y - 1995), b),
            lr(large, above / 3, b),
        ]

    u, v, r, s = density(small, 1.5)
    uu, vv, rr, ss = density(close[:, 4:], 8.0)
    data = np.column_stack(
        (
            old[:, [0, 1, 16, 12, 14, 11, 17]],
            u,
            v,
            r,
            s,
            old[:, 7],
            *deviation(mass, 3),
            *deviation(close, 12),
            *deviation(wide, 45),
            uu,
            vv,
            ss,
            rr,
        )
    )
    assert data.shape == (N, len(FIELDS) - 1) and np.isfinite(data).all()
    return data.astype("f4")


def prepare(y):
    if y >= 2014 and not LOCK.exists():
        raise ValueError("No choice")
    catalog = spatial.earlier(y)
    data = features(y, catalog)
    pack(CACHE / f"history-{y}.npz", x=data, last=int(catalog[0].max()))
    print(y, data.shape, flush=True)


def load(y):
    with np.load(CACHE / f"history-{y}.npz") as f:
        if f["last"] >= a.daynum(y) - 2:
            raise ValueError("Cutoff")
        return f["x"].astype(float)


if __name__ == "__main__":
    phase = sys.argv[1]
    pool(prepare, (HISTORY if phase == "dev" else ()) + years(phase))
