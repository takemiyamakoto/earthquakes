"""One row for each main shock and issue time, with what was known by then."""

import csv
import sys
from functools import cache
from pathlib import Path

import numpy as np
from scipy.spatial import cKDTree

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
OUT = HERE / "results"
TMP = ROOT / ".cache/makoto-sequence/v1"
sys.path.insert(0, str(ROOT / "research/makoto-yield"))
import places as pl  # noqa: E402

ev = pl.ev
sys.path.insert(0, str(HERE))
HOUR = 1 / 24
ISSUES = (HOUR, 0.25, 1.0, 3.0)
SPAN = 7.0
END = ev.a.daynum(2026, 12, 21)
PLACE = pl.NAMES[1:]


def revised(q):
    """Reports as in today's tables, each usable an hour after origin."""
    return dict(q=q, at=q[:, 0] + HOUR)


def provisional(q):
    """The eighth study's rule for first reports: 0.2 units and 10 km either way."""
    x = q.copy()

    def sign(v):
        return np.where(np.floor(v + 0.5).astype(np.int64) % 2 == 0, 1, -1)

    x[:, 1] = np.clip(x[:, 1] + np.rad2deg(10 / pl.R) * sign(q[:, 0] * 86400), -90, 90)
    x[:, 4] += 0.2 * sign(q[:, 0] * 864000)
    return dict(q=x, at=q[:, 0] + HOUR)


def recorded(q):
    """Magnitude and time of the first version USGS listed. 2026 only."""
    seen = revised(q)
    x, at = q.copy(), seen["at"].copy()
    at[q[:, 0] >= ev.a.daynum(2026)] = np.inf
    with (ROOT / "research/makoto-arrivals/results/arrivals.csv").open() as f:
        for r in csv.DictReader(f):
            t, first = ((ev.datetime.fromisoformat(r[k].replace("Z", "+00:00")) - ev.EPOCH).total_seconds() / 86400 for k in ("time", "first_indexed"))
            i = np.searchsorted(q[:, 0], t)
            for k in range(max(i - 3, 0), min(i + 4, len(q))):
                # Times in the archive are cut to seconds.
                if abs(q[k, 0] - t) < 1.5 / 86400 and abs(q[k, 4] - float(r["mag"])) < 0.05:
                    at[k], x[k, 4] = first, float(r["first_mag"])
    return dict(q=x, at=at)


def zone(tree, table, main):
    """Events near a main shock at (lat, lon, depth, mag), in order of time."""
    lat, lon, z, m = main
    size = pl.length(m)
    k = np.sort(tree.query_ball_point(ev.xyz(lat, lon)[0], pl.chord(30 + size)))
    k = k.astype(int)
    return k[np.abs(table[k, 3] - z) <= max(size, 60)]


def rows(q, p, seen=None, start=0.0):
    """q holds what happened, seen what was reported and when, p earlier sequences."""
    seen = seen or revised(q)
    s, at = seen["q"], seen["at"]
    i = np.searchsorted(q[:, 0], p[:, 0] - 1e-9)
    assert np.allclose(q[i, 0], p[:, 0], rtol=0, atol=1e-9) and np.allclose(q[i, 1], p[:, 1])
    i = i[(q[i, 0] >= start) & (at[i] <= q[i, 0] + ISSUES[0] + 1e-9) & (s[i, 4] >= 6 - 1e-9)]
    x, _ = pl.inputs(np.column_stack((q[i, 0], s[i, 1:], at[i])), q, p)
    real, said = (cKDTree(ev.xyz(v[:, 1], v[:, 2])) for v in (q, s))
    begin = ev.a.daynum(1973)
    out, early = [], []
    for n, j in enumerate(i):
        t, main = q[j, 0], s[j, 1:]
        a, b = zone(real, q, main), zone(said, s, main)
        a, b = a[a != j], b[b != j]
        before = a[(q[a, 0] < np.floor(t)) & (q[a, 4] >= 5 - 1e-9)]
        spans = np.unique(((q[before[q[before, 0] < t - pl.YEAR], 0] - begin) / 30).astype(int))
        usual = (len(spans) + 0.5) / (t - pl.YEAR - begin)
        lately = np.count_nonzero(q[before, 0] > t - 30)
        after = q[a][(q[a, 0] > t) & (q[a, 4] >= 5 - 1e-9)]
        b = b[(q[b, 0] > t) & (s[b, 4] >= 5 - 1e-9)]
        for issue in ISSUES:
            known = b[at[b] <= t + issue + 1e-9]
            if (s[known, 4] >= main[3]).any():
                break
            if t + issue + SPAN >= END:
                continue
            ahead = after[(after[:, 0] > t + issue) & (after[:, 0] <= t + issue + SPAN)]
            early += [(len(out), q[k, 0] - t, s[k, 4]) for k in known]
            y6 = np.count_nonzero(ahead[:, 4] >= 6 - 1e-9)
            out.append((j, t, issue, main[3], usual, lately, len(known), len(ahead), y6, *x[n, 1:]))
    out, early = np.array(out), np.array(early).reshape(-1, 3)
    return dict(
        id=out[:, 0].astype(int),
        t=out[:, 1],
        issue=out[:, 2],
        m=out[:, 3],
        usual=out[:, 4],
        lately=out[:, 5],
        n=out[:, 6],
        y=out[:, 7],
        y6=out[:, 8],
        place=out[:, 9:],
        early=early,
    )


def take(r, keep):
    """The same rows with only some kept."""
    new = np.cumsum(keep) - 1
    e = r["early"]
    e = e[keep[e[:, 0].astype(int)]].copy()
    e[:, 0] = new[e[:, 0].astype(int)]
    return {k: v[keep] for k, v in r.items() if k != "early"} | dict(early=e)


@cache
def table():
    path = TMP / "rows.npz"
    if not path.exists():
        q = pl.quakes()
        ev.write(path, **rows(q, pl.parents(q)))
    with np.load(path) as z:
        return {k: z[k] for k in z.files}


def year(t):
    return np.asarray(t, "datetime64[D]").astype("datetime64[Y]").astype(int) + 1970


if __name__ == "__main__":
    r = table()
    y = year(r["t"])
    print(len(r["t"]), "rows", len(np.unique(r["id"])), "main shocks", y.min(), y.max())
    # Early years only: later counts stay unread until the lock.
    old = y < 2014
    for issue in ISSUES:
        k = old & (r["issue"] == issue)
        print(f"{issue * 24:5.0f} h", k.sum(), "seen", r["n"][k].mean().round(2), "ahead", r["y"][k].mean().round(2), "any", (r["y"][k] > 0).mean().round(3), "any M6+", (r["y6"][k] > 0).mean().round(3))
