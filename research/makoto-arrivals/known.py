"""What late reports cost, and what updates are worth on top of what was known.

Every comparison is in nats per M5+ event over all cells, and all 24 hours
unless it says daily. "Known" forecasts read only reports USGS had listed.
"""

import csv
import json
from functools import cache
from unittest import mock

import numpy as np

import arrivals as ar
import assess
import soon_known as sk
from arrivals import FROM, HERE, HOURS, NR, REGION, TMP, TO, N, ev, ph

EVERY = 6
YEAR = 2026


@cache
def catalog():
    """ev.catalog() from late 2025 on, with the day each report was listed."""
    told, rows = sk.listing(), []
    for path in ev.CATALOGS:
        with path.open() as f:
            for r in csv.DictReader(f):
                if float(r["mag"]) >= 4 and r["time"] >= "2025-12-01":
                    at = (ev.datetime.fromisoformat(r["time"].replace("Z", "+00:00")) - ev.EPOCH).total_seconds() / 86400
                    rows.append((at, *(float(r[k] or "nan") for k in ("latitude", "longitude", "depth", "mag")), told.get(r["id"], at)))
    x = np.array(sorted(rows))
    full = ev.catalog()
    np.testing.assert_array_equal(x[:, :5], full[full[:, 0] >= x[0, 0]])
    return x


def shapes(issue, ids):
    """Hourly decay of the past week's reports that were listed by an issue."""
    x = catalog()
    seen = x[x[:, 5] < issue, :5]
    with mock.patch.object(ev, "catalog", lambda: seen):
        return ev.shapes(issue, ids)


def spells6(s):
    """Spells for issues every six hours."""
    s = s.copy()
    s[:, FROM] = np.minimum(np.ceil(s[:, FROM] / EVERY) * EVERY, HOURS)
    s[:, TO] = np.minimum(np.ceil(s[:, TO] / EVERY) * EVERY, HOURS)
    return s[s[:, FROM] < s[:, TO]]


@cache
def slow_fit():
    """The prompt physics fitted for six-hourly updates, as in cadence.py."""
    causes, left = ph.causes, ph.left
    with mock.patch.object(ph, "causes", lambda b, m: causes(b, m, EVERY)), mock.patch.object(ph, "left", lambda t: left(t, EVERY)):
        return ph.fit(range(2000, YEAR, 2), "prompt")


class Table:
    """Sums of a gain by quarter and region, with the usual resampling."""

    def __init__(self):
        b = ev.block(YEAR)
        self.day0, days = b["days"][0], b["days"]
        self.spot = b["spots"][b["event"]]
        self.e_day, self.e_cell, self.e_hour = self.spot // N - self.day0, self.spot % N, b["e_hour"]
        quarter, self.row = np.unique((days / assess.QUARTER).astype(int), return_inverse=True)
        self.size = (len(quarter), NR)
        self.at = self.row[self.e_day] * NR + REGION[self.e_cell]
        self.n = np.bincount(self.at, minlength=self.size[0] * NR).reshape(self.size)

    def told(self, gain, extra):
        d = np.bincount(self.at, gain, minlength=self.size[0] * NR).reshape(self.size)
        np.subtract.at(d, self.row, extra)
        return dict(gain=float(d.sum() / self.n.sum()), **assess.ranges([d], [self.n]))


def sums(grid):
    return np.array([np.bincount(REGION, g, minlength=NR) for g in grid])


def six_hourly(t, grids, eta):
    """Rates at events and expected counts of Soon reissued every six hours."""
    everywhere = np.arange(N)
    rate, still = np.empty(len(t.spot)), np.empty(len(t.spot))
    due = np.zeros((len(grids[0]), NR))
    for d in range(len(due)):
        for h in sk.SHIFTS:
            m = grids[h][d]
            total, hours = shapes(t.day0 + d + h / HOURS, everywhere)
            share = ph.shares(m, total, hours, eta)
            now = m[:, None] * share[:, :EVERY]
            due[d] += np.bincount(REGION, now.sum(1), minlength=NR)
            e = np.flatnonzero((t.e_day == d) & (t.e_hour >= h) & (t.e_hour < h + EVERY))
            rate[e] = now[t.e_cell[e], t.e_hour[e] - h]
            if h == 0:
                e = np.flatnonzero(t.e_day == d)
                still[e] = m[t.e_cell[e]] * share[t.e_cell[e], t.e_hour[e]]
    return rate, still, due


def checks(known):
    """Agreement with exact rebuilds on a few days, where M5+ then struck or not."""
    exact = np.load(sk.SCRATCH / "exact.npy")
    out = json.loads((sk.SCRATCH / "check.json").read_text())
    archive = np.array([m for _, m in ev.records.source(1, YEAR)])[list(sk.CHECKS)]
    counts, level = sk.issue(0)
    raw = counts[list(sk.CHECKS)] / level[list(sk.CHECKS), None]
    b = ev.block(YEAR)
    e = b["spots"][b["event"]]
    out["exact"] = []
    for j, d in enumerate(sk.CHECKS):
        near = np.unique(e[e // N == b["days"][0] + d] % N)
        q = np.log(raw[j] / exact[j])
        a = np.log(archive[j] / level[d] / exact[j])
        out["exact"].append(dict(
            day=int(d), total=float(raw[j].sum() / exact[j].sum()),
            mean_change=float(exact[j] @ np.abs(q) / exact[j].sum()),
            mean_change_of_archive=float(exact[j] @ np.abs(a) / exact[j].sum()),
            at_events=float(q[near].mean()) if len(near) else None, events=len(near),
        ))
    return out


def main():
    t = Table()
    b = ev.block(YEAR)
    archive = np.array([m for _, m in ev.records.source(1, YEAR)])
    known = {h: (lambda c: c[0].astype(float))(sk.issue(h)) for h in sk.SHIFTS}
    raw = np.memmap(TMP / "earlier/1.bin", "<f4", mode="r")
    earlier = np.array(raw.reshape(len(archive), -1, N)[:, 0], float)
    out = dict(events=int(t.n.sum()), checks=checks(known), daily={}, hourly={}, expected={})

    def daily(x, y):
        return t.told(np.log(x[t.e_day, t.e_cell] / y[t.e_day, t.e_cell]), sums(x) - sums(y))

    out["daily"] = {
        "known - complete": daily(known[0], archive),
        "complete - earlier": daily(archive, earlier),
        "known - earlier": daily(known[0], earlier),
    }
    fit = ph.model(YEAR, "prompt")
    rate, still, due = six_hourly(t, known, fit["eta"])
    s, _ = ar.recorded(5.0)
    start = dict(midnight=known[0], shapes=shapes)
    hourly = ar.run(s, "prompt", **start)
    slow = ar.physics(ar.block(spells6(s), **start), slow_fit())
    np.testing.assert_allclose(hourly["still"], still, rtol=1e-6)
    base = sums(known[0])
    soon = np.log(rate / still), due - base
    simple = np.log(slow["rate"] / hourly["still"]), slow["extra"]
    each = {
        "Soon every six hours - known midnight": soon,
        "simple every six hours - known midnight": simple,
        "Soon - simple, every six hours": (soon[0] - simple[0], soon[1] - simple[1]),
    }
    for j, name in enumerate(("simple", "ridge", "cart", "makoto")):
        each[f"{name} every hour - known midnight"] = hourly["gain"][j], hourly["extra"][j]
    each["makoto - simple, every hour"] = hourly["gain"][3] - hourly["gain"][0], hourly["extra"][3] - hourly["extra"][0]
    out["hourly"] = {k: t.told(*v) for k, v in each.items()}
    out["expected"] = dict(
        complete=float(archive.sum()), known=float(known[0].sum()), earlier=float(earlier.sum()),
        soon_six_hourly=float(due.sum()), simple_hourly=float(base.sum() + hourly["extra"][0].sum()),
    )
    seen = hourly["new"]
    out["log_gain"] = {
        name: dict(events=int(w.sum()), soon=float(soon[0][w].mean()), simple_six=float(simple[0][w].mean()), simple_hourly=float(hourly["gain"][0][w].mean()))
        for name, w in (("a report nearby", seen), ("no report nearby", ~seen))
    }
    (HERE / "results/soon.json").write_text(json.dumps(out, indent=1) + "\n")
    print(json.dumps(out, indent=1))


if __name__ == "__main__":
    main()
