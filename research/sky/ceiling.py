#!/usr/bin/env python3
"""The largest lunar rhythm that results/phase.json leaves room for, and its worth.

    python3 research/sky/ceiling.py

An effect 1 + a cos(phase - peak), the same everywhere, lines earthquakes up with a
resultant of a/2. Clustering adds noise, read from the false skies. The most is the
effect that would have measured as little as the real sky did in 5% of cases. Its
worth is the gain in nats per earthquake of a forecast that knew it exactly. It was
written after the phase test was scored, so it describes and does not confirm.
"""

import json
import math
from pathlib import Path

PHASE = Path(__file__).resolve().parent / "results" / "phase.json"


def bessel(x):
    """exp(-x) I0(x)."""
    if x > 30:
        return (1 + 1 / (8 * x) + 9 / (128 * x * x)) / math.sqrt(2 * math.pi * x)
    term = total = 1.0
    j = 1
    while term > 1e-16 * total:
        term *= (x / 2) ** 2 / j**2
        total += term
        j += 1
    return total * math.exp(-x)


def below(measured, true, noise, steps=800):
    """Chance that a true resultant plus noise in each direction measures less."""
    h = measured / steps
    middles = ((i + 0.5) * h for i in range(steps))
    return h * sum(x / noise**2 * math.exp(-((x - true) ** 2) / (2 * noise**2)) * bessel(x * true / noise**2) for x in middles)


def most(measured, noise):
    """The effect a that measures less than this in 5% of cases."""
    low, high = 0.0, 0.5
    for _ in range(50):
        middle = (low + high) / 2
        low, high = (middle, high) if below(measured, middle, noise) > 0.05 else (low, middle)
    return 2 * low


def worth(a, steps=20000):
    """Mean of (1 + a cos) ln(1 + a cos) over a cycle."""
    waves = (a * math.cos(2 * math.pi * (i + 0.5) / steps) for i in range(steps))
    return sum((1 + w) * math.log1p(w) for w in waves) / steps


if __name__ == "__main__":
    for row in json.loads(PHASE.read_text("utf-8"))["rows"]:
        noise = row["false_95"] / math.sqrt(-2 * math.log(0.05))
        a = most(row["resultant"], noise)
        print(f"{row['set']:13} {row['rhythm']:15} measured {200 * row['resultant']:4.1f}%  most {100 * a:4.1f}%  worth {worth(a):.4f}")
