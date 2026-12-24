#!/usr/bin/env python3
"""Compare the averaged nets with and without learned channels, from cached forecasts.

Run `latent final <days> known latent4` first. This rebuilds the scores in trial.rs
without using its code, then scores the two averages against each other. It was
written after the held-back years were opened, so it describes and does not confirm.
"""

import json
import math
import random
import sys
from collections import Counter, defaultdict
from pathlib import Path

CACHE = Path(__file__).resolve().parents[2] / ".cache"
FIRST, LAST = 2000, 2026
QUARTER = 91.3125


class Grid:
    """Equal-area cells, as in research/atlas/src/grid.rs."""

    def __init__(self, bands):
        widths = [
            math.floor(2 * bands * math.sin(math.pi * (i + 0.5) / bands) + 0.5)
            for i in range(bands)
        ]
        self.size = sum(widths)
        self.rings, self.ring, self.latlon, start = [], [], [], 0
        for i, w in enumerate(widths):
            lat = math.degrees(math.asin((2 * start + w) / self.size - 1))
            self.rings.append((start, w))
            self.ring += [i] * w
            self.latlon += [(lat, 360 * (j + 0.5) / w - 180) for j in range(w)]
            start += w

    def index(self, lat, lon):
        y = int(self.size * (1 + math.sin(math.radians(lat))) / 2)
        start, w = self.rings[self.ring[min(y, self.size - 1)]]
        return start + min(int((lon + 180) % 360 * w / 360), w - 1)


def read(name):
    return json.loads((CACHE / name).read_text())


def windows(days):
    """Drawn cells and three forecasts, as log ratios to the physics."""
    spots = read(f"next/spots-{days}-{LAST}-1.json")
    for i, kept in enumerate(spots):
        year = LAST - 2 * (len(spots) - 1 - i)
        if year < FIRST:
            continue
        tail = f"{days}-{year}-{len(kept)}-1.json"
        count = read(f"next/lean-{tail}")["count"]
        rate = read(f"next/four forests, 20 features-lean-{tail}")
        forests = [math.log(a / b) for a, b in zip(rate, count)]
        logs = {"forests": forests}
        for name in ("known", "latent4"):
            net = read(f"latent/next-{name}-{tail}")
            logs[name] = [0.5 * (a + b) for a, b in zip(net, forests)]
        yield year, kept, count, logs


def gain(chosen, a, b, once, block):
    """Gain per event of a over b, its 95% range, and without the extreme days."""
    sums, by_day = defaultdict(lambda: [0.0, 0]), Counter()
    for _, kept, count, logs in chosen:
        seen = set()
        for k, c, x, y in zip(kept, count, logs[a], logs[b]):
            total = sums[block[k["cell"]], int(k["issue"] / QUARTER)]
            place = k["cell"], k["issue"]
            if k["event"] is None:
                part = -k["mass"] * c * (math.exp(x) - math.exp(y))
            elif not once:
                part = x - y
                total[1] += 1
            elif place not in seen:
                seen.add(place)
                # ln of the chance of one or more, less that of none.
                odds = [
                    math.log(-math.expm1(-c * math.exp(v))) + c * math.exp(v)
                    for v in (x, y)
                ]
                part = odds[0] - odds[1]
                total[1] += 1
            else:
                continue
            total[0] += part
            by_day[k["issue"]] += part
    blocks = list(sums.values())
    n = sum(b[1] for b in blocks)
    rng, found = random.Random(3), []
    for _ in range(1000):
        pick = rng.choices(blocks, k=len(blocks))
        found.append(sum(b[0] for b in pick) / sum(b[1] for b in pick))
    found.sort()
    ordered = sorted(by_day.values())
    trimmed = sum(ordered[10:-10]) / n if len(ordered) > 100 else math.nan
    mean = sum(b[0] for b in blocks) / n
    return f"{mean:+.4f} [{found[25]:+.4f}, {found[974]:+.4f}] n={n} | {trimmed:+.4f}"


def main():
    days = sys.argv[1] if len(sys.argv) > 1 else "1"
    fine, wide = Grid(320), Grid(18)
    block = [wide.index(*at) for at in fine.latlon]
    every = list(windows(days))
    print("Gain per event | without the 10 best and 10 worst issue days")
    for label, a, b in (("2000-2013", 2000, 2014), ("2014-2025", 2014, 2026), ("2026", 2026, 2027)):
        chosen = [w for w in every if a <= w[0] < b]
        for base in ("forests", "known"):
            name = "the forests" if base == "forests" else "the control"
            for once in (False, True):
                kind = "each cell once" if once else "every event"
                score = gain(chosen, "latent4", base, once, block)
                print(f"{label}, {days} days, over {name}, {kind}: {score}", flush=True)


if __name__ == "__main__":
    main()
