"""Audit the sealed daily transfer from compact records with the Python standard library."""

from itertools import combinations_with_replacement
import argparse
import hashlib
import json
import math
from pathlib import Path

ROOT = Path(__file__).resolve().parent
OUT = ROOT / "results"
PERIODS = {
    "dev": range(2004, 2014, 2),
    "replay": range(2014, 2026, 2),
    "extension": [2026],
}
REFERENCES = (
    "Soon",
    "ridge",
    "cart",
    "originalRidge",
    "originalCart",
    "linear",
    "tree",
)


def read(file):
    return json.loads((OUT / file).read_bytes())


def require(ok, what):
    if not ok:
        raise ValueError(what)


def verify_weights(rows):
    worst = 0.0
    fits = 0
    for i, row in enumerate(rows):
        require(row["history"] == [r["year"] for r in rows[:i]], "History mismatch")
        for part in ("dynamic", "fixed"):
            moments = row["training"][part]
            n = len(moments["axes"])
            old = [r["training"][part] for r in rows[:i]]
            require(
                all(m["axes"] == moments["axes"] for m in old), "Pair ordering changed"
            )
            for key, weights in row["weights"][part].items():
                require(len(weights) == 3 + 2 * n, "Wrong dimension")
                fits += 1
                enabled = {0}
                if key in ("transfer", "chainsOnly"):
                    enabled.add(1)
                if key in ("tree", "oldTreeOnly"):
                    enabled.add(2)
                if key in ("transfer", "pairsOnly"):
                    enabled.update(range(3, n + 3))
                if key in ("tree", "pairTreeOnly"):
                    enabled.update(range(n + 3, 2 * n + 3))
                for j, v in enumerate(weights):
                    if j not in enabled:
                        require(v == 0.0, "Excluded coefficient")
                        continue
                    require(0 <= v <= 1, "Outside box")
                    # Differentiate each earlier block's quadratic directly at
                    # the published solution. No solver or transfer imports.
                    derivative = math.fsum(
                        r["b"][j]
                        - math.fsum(
                            w * h for w, h in zip(weights, r["H"][j], strict=True)
                        )
                        for r in old
                    )
                    if j == 0:
                        derivative -= 12 * v
                    elif j <= 2:
                        derivative -= 8 * (v - 0.5)
                    else:
                        derivative -= 25 * v + math.sqrt(
                            math.fsum(r["H"][j][j] for r in old)
                        )
                    violation = max(
                        0.0, derivative if v < 1 else 0.0, -derivative if v > 0 else 0.0
                    )
                    worst = max(worst, violation)
    require(worst < 1e-6, "Transfer stationarity mismatch")
    return fits, worst


def exact_range(values):
    """Multisets reproduce all ordered draws at their exact multiplicities."""
    n = len(values)
    options = []
    for sample in combinations_with_replacement(range(n), n):
        count = math.factorial(n) // math.prod(
            math.factorial(sample.count(i)) for i in range(n)
        )
        gain = math.fsum(values[i][0] for i in sample)
        events = sum(values[i][1] for i in sample)
        options.append((gain / events, count))
    require(sum(count for _, count in options) == n**n, "Incomplete draw inventory")
    endpoints = []
    for frac in (1, 39):
        mass = 0
        for value, count in sorted(options):
            mass += count
            if 40 * mass >= frac * n**n:
                endpoints.append(value)
                break
    return endpoints


def check_period(period, rows):
    s = read(period + ".json")
    worst = 0.0
    windows = 0
    for mode in ("revised", "delayed"):
        v = s[mode]
        group = [r[mode] for r in rows]
        require(sum(r["events"] for r in group) == v["events"], "Wrong denominator")
        for k, value in v["gains"].items():
            total = math.fsum(
                r["parts"][part]["gains"][k]
                for r in group
                for part in ("fixed", "dynamic")
            )
            worst = max(worst, abs(total / v["events"] - value))
            if k == "transfer":
                continue
            contrast = v["transferMinus"][k]
            pairs = [
                (r["gains"]["transfer"] - r["gains"][k], r["events"]) for r in group
            ]
            require(
                sum(delta > 0 for delta, _ in pairs) == contrast["positiveBlocks"],
                "Incorrect sign count",
            )
            recomputed = math.fsum(g for g, _ in pairs) / sum(n for _, n in pairs)
            worst = max(worst, abs(contrast["gain"] - recomputed))
            if period != "extension":
                interval = exact_range(pairs)
                windows += 1
                worst = max(
                    worst,
                    max(
                        abs(a - b)
                        for a, b in zip(interval, contrast["time"], strict=True)
                    ),
                )
        positive = all(v["gains"]["transfer"] > v["gains"][ref] for ref in REFERENCES)
        require(positive == v["allPointGainsPositive"], "Point signs disagree")
        if period == "replay":
            passes = v["gains"]["transfer"] >= 0.005 and all(
                v["transferMinus"][r][k][0] > 0
                for k in ("geographic", "time")
                for r in REFERENCES
            )
            require(passes == v["meetsReplayCriteria"], "Wrong gate decision")
    require(worst < 1e-10, "Score mismatch")
    return dict(checkedIntervals=windows, maxError=worst)


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("through", choices=tuple(PERIODS))
    args = p.parse_args()
    files = read("choice.json")["files"]
    for local, expected in files.items():
        path = ROOT.parents[2] / local
        if (
            path.is_relative_to(ROOT)
            and hashlib.sha256(path.read_bytes()).hexdigest() != expected
        ):
            raise ValueError(local)
    rows = []
    for phase, years in PERIODS.items():
        sample = [read(f"{year}.json") for year in years]
        print(phase, check_period(phase, sample))
        rows.extend(sample)
        if phase == args.through:
            break
    print("Fits and maximum derivative violation", *verify_weights(rows))


if __name__ == "__main__":
    main()
