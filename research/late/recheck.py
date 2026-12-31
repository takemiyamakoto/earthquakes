"""Scores the locked run again with separate code, and shows where the gain lies.

    python3 -I recheck.py    # one to four minutes, no packages needed

Reads the raw counts that `late final 1` kept in .cache/late, the drawn cells of
../soon and the tables of delays. It works out the level, the gains and their
ranges without any of the Rust code. Writes results/recheck.json. The parts under
"after the scores" were chosen once the scores were known and decide nothing.
"""
import array
import bisect
import csv
import json
import math
import random
from collections import defaultdict
from datetime import datetime
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
LISTING, SHARES, LATER, WRONG = "9c227b4a", "dc250e80", "9dbad288", "521fc7e7"
YEARS = list(range(2000, 2028, 2))
HALVES = ["m40 old quiet recent weigh", "m40 old quiet"]
SEEDS = range(6)


def day(s):
    return datetime.fromisoformat(s.replace("Z", "+00:00")).timestamp() / 86400


def given(name):
    for folder in ("soon", "next"):
        path = ROOT / f".cache/{folder}/{name}-1.json"
        if path.exists():
            return json.loads(path.read_text())
    raise SystemExit(f"{name} is missing")


def table(name):
    return json.loads((ROOT / ".cache/late/delays" / name).read_text())


class Grid:
    """Equal-area cells, as in ../atlas/src/grid.rs."""

    def __init__(self, bands):
        self.widths = [int(math.floor(2 * bands * math.sin(math.pi * (i + 0.5) / bands) + 0.5)) for i in range(bands)]
        self.n, self.starts, self.lats, k = sum(self.widths), [], [], 0
        for w in self.widths:
            self.starts.append(k)
            self.lats.append(math.degrees(math.asin((2 * k + w) / self.n - 1)))
            k += w

    def place(self, i):
        r = bisect.bisect_right(self.starts, i) - 1
        return self.lats[r], 360 * (i - self.starts[r] + 0.5) / self.widths[r] - 180

    def index(self, lat, lon):
        y = min(int(self.n * (1 + math.sin(math.radians(lat))) / 2), self.n - 1)
        r = bisect.bisect_right(self.starts, y) - 1
        return self.starts[r] + min(int(((lon + 180) % 360) * self.widths[r] / 360), self.widths[r] - 1)


FINE, WIDE = Grid(320), Grid(18)
EVENTS = []
for name in ("history", "catalog", "confirm-2026"):
    with (ROOT / f"data/{name}.csv").open() as f:
        EVENTS += [(day(r["time"]), r["id"], float(r["mag"]), float(r["latitude"]), float(r["longitude"])) for r in csv.DictReader(f)]
EVENTS.sort()
with (ROOT / ".cache/late/delays/listed-1.csv").open() as f:
    TOLD = {r["id"]: day(r["listed"]) for r in csv.DictReader(f)}
SPOTS = given("spots-1-2026")[4:]
NEW = [given(f"60 from old, cells-1-{y}") for y in YEARS]


def raw(arm, tag, parts=HALVES, sets=4):
    """Mean counts of an arm at the cells of each window, before the level."""
    out = []
    for y in YEARS:
        total = None
        for part in parts:
            a = array.array("d")
            a.frombytes((ROOT / f".cache/late/counts, {part}, {arm}, {tag}-1-{y}-3").read_bytes())
            a = a[len(a) // 2 :]
            total = a if total is None else [p + q for p, q in zip(total, a)]
        out.append([v / (len(parts) * sets) for v in total])
    return out


def still_due(shares):
    """Share of M5+ in a region still to be listed at an age."""
    ages, late = shares["ages_days"], {n: [1 - x for x in v[3]] for n, v in shares["share"].items()}

    def of(region, age):
        v, n = late[region], bisect.bisect_right(ages, age)
        if age <= 0:
            return 1.0
        if n == 0:
            return 1 - (1 - v[0]) * age / ages[0]
        if n == len(ages):
            return 0.0
        a, b = math.log(ages[n - 1]), math.log(ages[n])
        w = (math.log(age) - a) / (b - a)
        return v[n - 1] * (1 - w) + v[n] * w

    return of


def region(shares, lat, lon):
    for name, rule in shares["regions"].items():
        for s, n, w, e in rule["boxes"]:
            if s <= lat <= n and (w <= lon <= e if w <= e else lon >= w or lon <= e):
                return name
    return list(shares["regions"])[-1]


def score(counts, shares=None):
    """For each window, log counts at the earthquakes and expected counts at the new cells, after the level."""
    hits, due, homes = [], [], {}
    for spots, c in zip(SPOTS, counts):
        for s, v in zip(spots, c):
            if s["event"] is not None:
                hits.append((s["issue"] + 1, TOLD[EVENTS[s["event"]][1]]))
            elif s["mass"] > 0:
                due.append((s["issue"] + 1, s["mass"] * v, s["cell"]))
    hits.sort()
    due.sort()
    ended, over, total = [h[0] for h in hits], [d[0] for d in due], [0.0]
    for d in due:
        total.append(total[-1] + d[1])
    waits, known, memo = still_due(shares) if shares else None, {}, {}

    def level(t):
        if t in memo:
            return memo[t]
        a, b = (bisect.bisect_right(ended, x + 1e-9) for x in (t - 365, t))
        got = sum(h[1] < t for h in hits[a:b])
        last = bisect.bisect_right(over, t + 1e-9)
        want = total[last] - total[bisect.bisect_right(over, t - 365 + 1e-9)]
        if shares:
            for end, n, cell in due[bisect.bisect_right(over, t - 150 + 1e-9) : last]:
                if cell not in homes:
                    homes[cell] = region(shares, *FINE.place(cell))
                key = homes[cell], round(t - end + 0.5, 6)
                if key not in known:
                    known[key] = waits(*key)
                want -= n * known[key]
        memo[t] = (300 + got) / (300 + want)
        return memo[t]

    out = []
    for spots, new, c in zip(SPOTS, NEW, counts):
        logs = [math.log(v * level(s["issue"])) for s, v in zip(spots, c) if s["event"] is not None]
        out.append((logs, [m * v * level(t) for (_, t, m), v in zip(new, c[len(spots) :])]))
    return out


def unit(lat, lon):
    a, b = math.radians(lat), math.radians(lon)
    return math.cos(a) * math.cos(b), math.cos(a) * math.sin(b), math.sin(a)


LARGE = [(e[0], unit(e[3], e[4])) for e in EVENTS if e[2] > 6.45]
WHEN = [b[0] for b in LARGE]


def after_large(cell, t):
    """Whether an M6.5+ struck within 300 km in the 30 days before an issue."""
    near = LARGE[bisect.bisect_left(WHEN, t - 30) : bisect.bisect_left(WHEN, t)]
    p = unit(*FINE.place(cell)) if near else None
    return any(sum(a * b for a, b in zip(p, q)) >= math.cos(300 / 6371) for _, q in near)


HOME = {}


def item(cell, t):
    """The block that a cell and issue is resampled with, and whether a large one had struck."""
    if cell not in HOME:
        HOME[cell] = WIDE.index(*FINE.place(cell))
    return HOME[cell] + 10_000 * int(t / 91.3125), after_large(cell, t)


HITS = [[item(s["cell"], s["issue"]) for s in w if s["event"] is not None] for w in SPOTS]
CELLS = [[item(c, t) for c, t, _ in w] for w in NEW]
SPANS = {"2014-2025": [i for i, y in enumerate(YEARS) if 2014 <= y < 2026], "2026": [len(YEARS) - 1]}


def blocks(a, b, windows, keep=(True, False)):
    out = defaultdict(lambda: [0.0, 0.0])
    for i in windows:
        for (k, near), p, q in zip(HITS[i], a[i][0], b[i][0]):
            if near in keep:
                out[k][0] += p - q
                out[k][1] += 1
        for (k, near), p, q in zip(CELLS[i], a[i][1], b[i][1]):
            if near in keep:
                out[k][0] -= p - q
    return list(out.values())


def gain(found):
    return sum(v[0] for v in found) / sum(v[1] for v in found)


def interval(found, seed):
    draw = random.Random(seed)
    all_ = sorted(gain(draw.choices(found, k=len(found))) for _ in range(2000))
    return [round(all_[50], 4), round(all_[1949], 4)]


def calibration(a, windows, keep=(True, False)):
    want = sum(e for i in windows for (_, near), e in zip(CELLS[i], a[i][1]) if near in keep)
    return round(want / sum(near in keep for i in windows for _, near in HITS[i]), 3)


def main():
    both = f"{LISTING} {SHARES}"
    aware = score(raw("aware", both), table("shares-2000.json"))
    aware[-1] = score(raw("aware", f"{LISTING} {LATER}"), table("shares-2026.json"))[-1]
    arms = {
        "aware": aware,
        "unchanged": score(raw("unchanged", LISTING)),
        "large": score(raw("large", LISTING, ["lean"], 1)),
        "aware with wrong shares": score(raw("aware", f"{LISTING} {WRONG}"), table("shares-wrong.json")),
    }
    pairs = [("aware", b) for b in list(arms)[1:]] + [("unchanged", "large")]
    run = json.loads((HERE / "results/final-1.json").read_text())["new cells"]
    out = {"gains": {}, "after the scores": {}}
    for span, windows in SPANS.items():
        for a, b in pairs:
            name, found = f"{a} over {b}", blocks(arms[a], arms[b], windows)
            theirs = run[span]["gains"][name]["gain"]
            assert abs(gain(found) - theirs) < 5e-5, (name, span, gain(found), theirs)
            out["gains"][f"{name}, {span}"] = dict(gain=round(gain(found), 4), intervals=[interval(found, s) for s in SEEDS])
    late = out["after the scores"]
    for span, windows in SPANS.items():
        for name, near in (("within 300 km and 30 days after M6.5+", True), ("elsewhere", False)):
            late[f"{span}, {name}"] = dict(
                recorded=sum(v[1] == near for i in windows for v in HITS[i]),
                expected={k: calibration(a, windows, (near,)) for k, a in arms.items()},
                gains={
                    f"{a} over {b}": dict(gain=round(gain(found), 4), interval=interval(found, 0))
                    for a, b in pairs
                    for found in [blocks(arms[a], arms[b], windows, (near,))]
                },
            )
    found = sorted(blocks(aware, arms["unchanged"], SPANS["2014-2025"]), key=lambda v: -abs(v[0]))
    late["aware over unchanged, 2014-2025, without the block that matters most"] = round(gain(found[1:]), 4)
    (HERE / "results/recheck.json").write_text(json.dumps(out, indent=1) + "\n")
    print(json.dumps(out, indent=1))


if __name__ == "__main__":
    main()
