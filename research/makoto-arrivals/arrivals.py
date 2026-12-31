"""Hourly forecasts for 2026 from reports as USGS held them at each hour.

Physics, corrections and midnight grids are the locked ones of
research/makoto-refresh, read and never written. A report here is a list of
spells. Each spell has the values USGS preferred over some hours of its day.
"""

import json
import sys
from functools import cache
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent / "makoto-refresh"))
import events as ev  # noqa: E402
import learners as le  # noqa: E402
import physics as ph  # noqa: E402
import rows  # noqa: E402
import score  # noqa: E402
import seal  # noqa: E402
from events import HOURS, NR, REGION, N  # noqa: E402

sys.path.insert(0, str(HERE))
import collect  # noqa: E402

TMP = collect.TMP
YEAR = 2026
MS = 86_400_000
SEED = 9
# Columns of a spell. It may be read in hours FROM <= k < TO of its UTC day.
TIME, LAT, LON, DEPTH, MAG, USE, FROM, TO = range(8)


@cache
def histories():
    kept = [json.loads(line) for line in collect.KEPT.read_text().splitlines()]
    return {h["id"]: h for h in kept if "origins" in h}


def versions(h, before=np.inf):
    """Every origin with the day it was indexed, oldest first."""
    out = []
    for q in h["origins"]:
        if q["index"] / MS < before:
            mag = None if q["magnitude"] is None else float(q["magnitude"])
            depth = float(q["depth"]) if q["depth"] not in (None, "") else np.nan
            place = None if q["latitude"] is None else (float(q["latitude"]), float(q["longitude"]), depth)
            out.append((q["index"] / MS, (q["source"], q["code"]), q["status"], q["weight"], mag, place))
    return sorted(out, key=lambda v: v[0])


def preferred(seen):
    """The values USGS showed after these versions, or None."""
    last = {}
    for v in seen:
        last[v[1]] = v
    live = [v for v in last.values() if v[2] != "DELETE" and v[4] is not None and v[5] is not None]
    return max(live, key=lambda v: (v[3], v[0])) if live else None


def spells(time, listed, least):
    """Rows for one report. `time` is its revised origin in days."""
    day = int(np.floor(time))
    start = [int(ev.first_hour(np.array(max(v[0], time)), day)) for v in listed]
    out, first = [], None
    for k in sorted({s for s in start if s < HOURS}):
        v = preferred([w for w, s in zip(listed, start) if s <= k])
        if out and out[-1][TO] == HOURS:
            out[-1][TO] = k
        if v and v[4] >= least - 1e-9:
            first = v[0] if first is None else first
            out.append([time, *v[5], v[4], max(first, time), k, HOURS])
    # Neighbors with the same values are one spell.
    joined = []
    for s in out:
        if joined and joined[-1][TO] == s[FROM] and np.array_equal(joined[-1][LAT:USE], s[LAT:USE], equal_nan=True):
            joined[-1][TO] = s[TO]
        else:
            joined.append(s)
    return joined


def delay(h):
    """Days from the revised origin to the first origin with a magnitude."""
    first = [v[0] for v in versions(h) if v[4] is not None and v[2] != "DELETE"]
    return max(first[0] - h["time"] / MS, 0) if first else None


@cache
def table():
    """Identifier, revised time, place, depth and magnitude of every M4+ report."""
    import csv

    ids, x = [], []
    for name in collect.TABLES:
        with (collect.ROOT / name).open() as f:
            for r in csv.DictReader(f):
                if collect.START <= r["time"] < collect.END and float(r["mag"]) >= 4:
                    at = ev.datetime.fromisoformat(r["time"].replace("Z", "+00:00")) - ev.EPOCH
                    ids.append(r["id"])
                    x.append([at.total_seconds() / 86400, *(float(r[k] or "nan") for k in ("latitude", "longitude", "depth", "mag"))])
    order = np.argsort([v[0] for v in x], kind="stable")
    return [ids[j] for j in order], np.array(x)[order]


@cache
def delays():
    """Days from origin to first index of every M4+ report.

    Those without a history get the delay of a sampled report of similar size
    from the same region, or from anywhere if it has fewer than ten.
    """
    ids, x = table()
    known = histories()
    region = REGION[ev.cell(x[:, 1], x[:, 2])]
    waits = [[], []]
    for j, k in enumerate(ids):
        if k in known and x[j, 4] < collect.ALL_FROM - 1e-9 and delay(known[k]) is not None:
            waits[int(x[j, 4] >= 4.5 - 1e-9)].append((region[j], delay(known[k])))
    rng = np.random.default_rng(SEED)
    out = np.empty(len(ids))
    for j, k in enumerate(ids):
        own = delay(known[k]) if k in known else None
        if own is None:
            mine = waits[int(x[j, 4] >= 4.5 - 1e-9)]
            near = [w for r, w in mine if r == region[j]]
            pool = near if len(near) >= 10 else [w for _, w in mine]
            own = pool[rng.integers(len(pool))]
        out[j] = own
    return out


def recorded(least, before=np.inf):
    """Spells of all reports of at least this size, and how they were timed."""
    ids, x = table()
    known = histories()
    late = delays()
    out, how = [], dict(history=0, drawn=0, unused=0)
    for j, k in enumerate(ids):
        if k in known:
            how["history"] += 1
            out += spells(x[j, 0], versions(known[k], before), least)
        elif x[j, 4] >= least - 1e-9:
            use = x[j, 0] + late[j]
            how["drawn"] += 1
            if use < before:
                out += spells(x[j, 0], [(use, k, "UPDATE", 0, x[j, 4], tuple(x[j, 1:4]))], least)
        else:
            how["unused"] += 1
    return np.array(out), how


def simulated(mode):
    """The eighth study's arrivals, in the same form."""
    t = ev.block(YEAR)[f"{mode}_trig"]
    k = np.minimum(ev.first_hour(t[:, 5], np.floor(t[:, 0])), HOURS)
    return np.column_stack((t, k, np.full(len(t), HOURS)))


def block(s, midnight=None, shapes=ev.shapes):
    """Cells within reach of each spell and the midnight forecast there.

    `midnight` replaces the archived grids, one row for each day.
    """
    old = ev.block(YEAR)
    i, c = ev.nearby(s[:, LAT], s[:, LON], ev.reach(s[:, MAG]))
    day = np.floor(s[:, TIME]).astype(np.int64)
    pair = day[i] * N + c
    event = old["spots"][old["event"]]
    spots = np.unique(np.concatenate((event, pair)))
    s_day, s_cell = spots // N, spots % N
    base, total = np.empty(len(spots)), np.empty(len(spots))
    hours = np.empty((len(spots), HOURS), np.float32)
    keep = {k: old[k] for k in ("days", "region", "e_time", "e_mag", "e_hour")}
    if midnight is None:
        midnight = (m for _, m in ev.records.source(1, YEAR))
    else:
        keep["region"] = np.array([np.bincount(REGION, m, minlength=NR) for m in midnight])
    for day, m in zip(keep["days"], midnight, strict=True):
        lo, hi = np.searchsorted(s_day, [day, day + 1])
        ids = s_cell[lo:hi]
        base[lo:hi] = m[ids]
        total[lo:hi], hours[lo:hi] = shapes(day, ids)
    at = dict(spots=spots, base=base, total=total, hours=hours, event=np.searchsorted(spots, event))
    return keep | at | dict(spell=s, i=i, spot=np.searchsorted(spots, pair))


def physics(b, fit):
    """Rates at events before and after updating, and the extra expected counts."""
    v, s = np.array(fit["v"]), b["spell"]
    c, p, level = np.exp(v[2]), v[3], np.exp(v[7])
    day = np.floor(s[:, TIME])
    size, s2 = ph.yields(s[:, MAG], v), ph.scale2(s[:, MAG], v)
    order = np.argsort(b["spot"], kind="stable")
    i, spot = b["i"][order], b["spot"][order]
    lo, hi = np.searchsorted(spot, b["event"]), np.searchsorted(spot, b["event"], side="right")
    e = np.repeat(np.arange(len(lo)), hi - lo)
    j = i[np.concatenate([np.arange(x, y) for x, y in zip(lo, hi)]).astype(int)]
    hour = b["e_hour"][e]
    on = (s[j, FROM] <= hour) & (hour < s[j, TO])
    e, j, hour = e[on], j[on], hour[on]
    box = ev.offsets(s[j, LAT], s[j, LON], b["spots"][b["event"][e]] % N)
    x0 = day[j] + hour / HOURS - s[j, TIME]
    part = size[j] * ev.mass(box, s2[j]) * (ph.omori(x0 + 1 / HOURS, c, p) - ph.omori(x0, c, p))
    new = np.bincount(e, part, minlength=len(b["event"]))
    at = b["event"]
    share = ph.shares(b["base"][at], b["total"][at], b["hours"][at], fit["eta"])
    still = b["base"][at] * share[np.arange(len(at)), b["e_hour"]]
    cell = b["spots"][b["spot"]] % N
    a0, a1 = (day + s[:, k] / HOURS - s[:, TIME] for k in (FROM, TO))
    time = ph.omori(a1, c, p) - ph.omori(a0, c, p)
    mass = ev.mass(ev.offsets(s[b["i"], LAT], s[b["i"], LON], cell), s2[b["i"]])
    place = (day.astype(int) - b["days"][0])[b["i"]] * NR + REGION[cell]
    due = np.bincount(place, (size * time)[b["i"]] * mass, minlength=len(b["days"]) * NR)
    return dict(still=still, rate=level * still + new, new=new, extra=(level - 1) * b["region"] + due.reshape(-1, NR))


def inputs(b, fit):
    """The rows of research/makoto-refresh/rows.py, with reports that can change."""
    v, s = np.array(fit["v"]), b["spell"]
    c, p = np.exp(v[2]), v[3]
    order = np.argsort(b["spot"], kind="stable")
    i, q = b["i"][order], b["spot"][order]
    spots, first = np.unique(q, return_index=True)
    row = np.repeat(np.arange(len(spots)), np.diff(np.r_[first, len(q)]))
    size, s2 = ph.yields(s[:, MAG], v), ph.scale2(s[:, MAG], v)
    box = ev.offsets(s[i, LAT], s[i, LON], b["spots"][q] % N)
    r2 = ((box[:, 0] + box[:, 1]) / 2) ** 2 + ((box[:, 2] + box[:, 3]) / 2) ** 2
    weight = size[i] * ev.mass(box, s2[i])
    base, total = b["base"][spots], b["total"][spots]
    share = ph.shares(base, total, b["hours"][spots], fit["eta"])
    old = np.exp(v[7]) * base[:, None] * share
    counts = np.zeros((len(b["spots"]), HOURS), np.int16)
    np.add.at(counts, (b["event"], b["e_hour"]), 1)
    counts = counts[spots]
    age0 = np.floor(s[:, TIME]) - s[:, TIME]
    out = []
    for k in range(1, HOURS):
        on = (s[i, FROM] <= k) & (k < s[i, TO])
        ii, rr = i[on], row[on]
        if not len(ii):
            continue
        x0 = age0[ii] + k / HOURS
        part = weight[on] * (ph.omori(x0 + 1 / HOURS, c, p) - ph.omori(x0, c, p))
        new = np.bincount(rr, part, minlength=len(spots))
        rate = new + old[:, k]
        use = new > rows.SHARE * rate
        if not use.any():
            continue
        o2 = np.lexsort((np.arange(len(part)), -part, rr))
        head = np.unique(rr[o2], return_index=True)
        main = np.full(len(spots), -1)
        main[head[0]] = o2[head[1]]
        m = main[use]
        j = ii[m]
        since = s[ii, TIME] > s[ii[np.maximum(main, 0)], TIME][rr]
        later = np.bincount(rr[since], minlength=len(spots))[use]
        known = np.bincount(rr, minlength=len(spots))[use]
        fresh = np.bincount(rr, part * (x0 < 3 / 24), minlength=len(spots))[use]
        wait = s[j, USE] - s[j, TIME]
        due = size[j] * ph.omori(np.maximum(x0[m] - wait, 0), c, p)
        depth = np.nan_to_num(s[j, DEPTH], nan=10.0)
        x = np.column_stack((
            np.log(new[use] / old[use, k]),
            np.log(base[use]),
            s[j, MAG] - 5,
            np.log(x0[m] * 24),
            np.log1p(r2[on][m] / s2[j]),
            np.log1p(known),
            np.log((later + 0.5) / (due + 0.5)),
            fresh / new[use],
            np.log((total[use] + 1e-6) / base[use]),
            np.log(share[use, k] * HOURS),
            np.log1p(np.maximum(depth, 0) / 30),
        ))
        cell = b["spots"][spots[use]]
        out.append((x, rate[use], counts[use, k], cell // N, cell % N, np.full(len(x), k)))
    x, rate, n, day, cell, hour = (np.concatenate(z) for z in zip(*out))
    return dict(x=x.astype(np.float32), rate=rate, n=n, day=day, cell=cell, hour=hour)


@cache
def record(mode):
    """The regional record input. It ends with the 2024-25 block."""
    got, due = np.zeros(NR), np.zeros(NR)
    for past in range(ph.FIRST_FIT, YEAR, 2):
        with np.load(rows.path(past, mode)) as z:
            g = REGION[z["cell"]]
            got += np.bincount(g, z["n"], minlength=NR)
            due += np.bincount(g, z["rate"], minlength=NR)
    return np.log((got + 5) / (due + 5))


def run(s, mode, **midnight):
    """Log gain at events and extra expected counts of the four hourly forecasts."""
    fit, strength = ph.model(YEAR, mode), seal.verify()["strength"][mode]
    b = block(s, **midnight)
    main, r = physics(b, fit), inputs(b, fit)
    x = np.column_stack((r["x"], record(mode)[REGION[r["cell"]]]))
    m = json.loads(le.modelpath(YEAR, mode).read_text())
    move = np.vstack([le.moves(m, part) for part in np.array_split(x.astype(float), 24)])
    event = b["spots"][b["event"]]
    e_day, e_cell = event // N, event % N
    at = score.match(r, e_day, e_cell, b["e_hour"])
    np.testing.assert_allclose(main["rate"][at >= 0], r["rate"][at[at >= 0]], rtol=1e-6)
    assert np.count_nonzero(at >= 0) == r["n"].sum()
    gain, extra = [np.log(main["rate"] / main["still"])], [main["extra"]]
    place, size = (r["day"] - b["days"][0]) * NR + REGION[r["cell"]], len(b["days"]) * NR
    for j, kind in enumerate(le.KINDS):
        up = le.factor(move[:, j], strength[kind])
        gain.append(gain[0] + np.where(at >= 0, np.log(up[at]), 0))
        extra.append(extra[0] + np.bincount(place, r["rate"] * (up - 1), minlength=size).reshape(-1, NR))
    return dict(
        gain=np.array(gain), extra=np.array(extra), base=b["region"], days=b["days"],
        e_day=e_day, e_region=REGION[e_cell], e_mag=b["e_mag"], e_hour=b["e_hour"],
        still=main["still"], rate=main["rate"], new=main["new"] > 0, inside=at >= 0,
    )
