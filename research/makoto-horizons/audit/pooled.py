"""Compare published results with saved issues, previous controls and exact resampling."""

from collections import Counter
from itertools import combinations_with_replacement
from math import factorial, fsum, prod
import json
import sys

from reconstruct import (
    HERE,
    WORK,
    CACHE,
    PERIODS,
    N,
    LOCK,
    authorized,
    digest,
    error,
    read,
    require,
    source,
)
import numpy as np


NAMES = (
    "Soon",
    "priorRidge",
    "priorCart",
    "priorMix",
    "anchor",
    "separate-ridge",
    "separate-cart",
    "separate-makoto",
    "direct-ridge",
    "direct-cart",
    "direct-makoto",
)
BASE = ("Soon", "ridge", "cart", "mix")
REPORTS = ("revised", "delayed")
REF = WORK / "references"


def multiplicities(n):
    require(2 <= n <= 6, "number of windows")
    # Each multiset contributes n! / product(m_i!) ordered draws.
    weights = []
    for indexes in combinations_with_replacement(range(n), n):
        multiplicity = Counter(indexes)
        k = factorial(n) // prod(factorial(v) for v in multiplicity.values())
        weights.append(([multiplicity[i] for i in range(n)], k))
    require(sum(k for _, k in weights) == n**n, "missing draw")
    return weights


def limits(values, freq):
    # Linear interpolation at 1/40 and 39/40 on the expanded sorted sample.
    order = np.argsort(values)
    cumulative = np.cumsum(freq[order])
    result = []
    for r in (1, 39):
        low, rem = divmod((int(cumulative[-1]) - 1) * r, 40)
        lo, hi = order[
            np.searchsorted(cumulative, [low, low + int(rem > 0)], side="right")
        ]
        result.append(float(((40 - rem) * values[lo] + rem * values[hi]) / 40))
    return result


def intervals(windows, chosen, published):
    widths = len(windows)
    require(chosen in NAMES, chosen)
    if widths == 1:
        require(
            all(
                m["rangeWindow"] is None and m["pairedWindow"] is None
                for m in published.values()
            ),
            "one-window range",
        )
        return None
    draws = multiplicities(widths)
    freq = np.array([k for _, k in draws], dtype=np.int64)
    matrix = np.asarray([mix for mix, _ in draws], dtype=int)
    all_counts = matrix @ np.asarray(windows)
    scores = all_counts[:, 1:] / all_counts[:, [0]]
    worst = 0.0
    for i, name in enumerate(NAMES):
        gain = scores[:, i]
        delta = scores[:, NAMES.index(chosen)] - gain
        for estimates, key in ((gain, "rangeWindow"), (delta, "pairedWindow")):
            worst = max(
                worst, error(limits(estimates, freq), published[name][key], 1e-10)
            )
    return worst


def issues(h, years):
    blocks = []
    for y in years:
        ledger = source.ledger(h, y)
        with np.load(CACHE / f"replay-{h}-{y}.npz", allow_pickle=False) as d:
            labels = d["labels"]
            np.testing.assert_array_equal(d["t"], [row["t"] for row in ledger])
            np.testing.assert_array_equal(
                labels[:, :2], [[row["n"], row["occupied"]] for row in ledger]
            )
            stats = d["daily"]
            require(stats.shape == (2, len(ledger), len(NAMES), 38), "shape")
            np.testing.assert_array_equal(stats[:, :, :, 8::3].sum(-1), N)
            np.testing.assert_array_equal(
                stats[:, :, :, 10::3].sum(-1),
                np.broadcast_to(labels[None, :, 1, None], stats.shape[:3]),
            )
            blocks.append((labels, stats))
    return blocks


def totals(blocks, scenario, chosen, record):
    models = record["methods"]
    labels = np.vstack([a for a, _ in blocks])
    rows = np.vstack([b[scenario] for _, b in blocks])
    n = int(labels[:, 0].sum())
    occupied = int(labels[:, 1].sum())
    for key, t in (
        ("events", n),
        ("occupied", occupied),
        ("issues", len(labels)),
        ("cellIssues", len(labels) * N),
    ):
        require(record[key] == t, key)
    windows = []
    for (data, stats), old in zip(blocks, record["windows"], strict=True):
        events = int(data[:, 0].sum())
        require(events == old["events"], "window events")
        gains = []
        for j, name in enumerate(NAMES):
            fields = stats[scenario, :, j, :]
            g = (
                fsum(fields[:, 2])
                + fsum(fields[:, 3])
                + fsum(data[:, 2])
                - fsum(fields[:, 0])
            )
            error(g / events, old[name], 1e-9)
            gains.append(g)
        windows.append([events, *gains])
    maxi = 0.0
    for j, name in enumerate(NAMES):
        check = models[name]
        fields = rows[:, j, :]
        values = np.asarray([fsum(series) for series in fields.T])
        rate, score, first, repeat, sse, ll, hit, hit_occ = values[:8]
        bands = values[8:].reshape(10, 3)
        np.testing.assert_array_equal(
            [n - hit, occupied - hit_occ], [check["misses"], check["occupiedMisses"]]
        )
        maxi = max(maxi, error(bands, check["bands"]))
        world = fsum(
            labels[:, 0] * np.log(fields[:, 0] / labels[:, 2])
            + labels[:, 2]
            - fields[:, 0]
        )
        for key, value in {
            "expected": rate,
            "totalGain": score,
            "first": first,
            "repeat": repeat,
            "score": fsum(labels[:, 3]) + score,
            "globalRate": world / n,
            "spatial": (score - world) / n,
            "gain": score / n,
            "brier": 1e6 * sse / (len(labels) * N),
            "log": ll,
            "error": fsum(abs(bands[:, 1] - bands[:, 2])) / occupied,
            "expectedOccupied": fsum(bands[:, 1]),
            "choiceMinus": (fsum(rows[:, NAMES.index(chosen), 1]) - score) / n,
        }.items():
            maxi = max(maxi, error(value, check[key]))
    return maxi, intervals(windows, chosen, models)


def compare_old(phase, s, h, record):
    if phase == "dev":
        old = read(REF / "development-2008.json")[s][str(h)]
    else:
        old = read(REF / "references.json")[phase][s][str(h)]
    for key in ("events", "issues", "cellIssues", "occupied"):
        require(old[key] == record[key], "historical denominator")
    maximum = 0.0
    for key, label in zip(BASE, NAMES[:4], strict=True):
        prior = old["models"][key]
        # At 7 and 30 days the historical Soon count table did not store
        # the Bernoulli total. Check that field in the archived conversion.
        if key == "Soon" and h != 1 and phase != "dev":
            older = WORK.parent / "reliability-next/results" / f"{phase}.json"
            require(
                digest(older)
                == read(REF / "inputs.json")[str(older.relative_to(WORK.parents[1]))],
                "probability source",
            )
            prior = dict(
                prior, log=read(older)[s][str(h)]["probabilities"]["Soon"]["log"]
            )
        current = record["methods"][label]
        for name in ("gain", "score", "expected", "brier", "log", "bandError"):
            other = "error" if name == "bandError" else name
            maximum = max(maximum, error(current[other], prior[name]))
        if phase != "dev":
            hits = prior if h == 1 else read(REF / "area.json")[phase][str(h)][s][key]
            for name in ("misses", "occupiedMisses"):
                require(current[name] == hits[name], "historical misses")
    return maximum


def run(phase):
    require(
        digest(HERE / "POOL.md") == (HERE / "POOL.sha256").read_text().split()[0],
        "pool plan",
    )
    authorized(phase)
    require(LOCK.is_file(), "no published decision")
    source_file = WORK / f"results/{phase}.json"
    report = read(source_file)
    selected = read(LOCK)["winner"] + "-makoto"
    validation = {s: {} for s in REPORTS}
    for h in (1, 7, 30):
        groups = issues(h, PERIODS[phase])
        for i, s in enumerate(REPORTS):
            row = report[s][str(h)]
            peak, window = totals(groups, i, selected, row)
            old = compare_old(phase, s, h, row)
            validation[s][str(h)] = dict(
                referenceError=old, pooledError=peak, intervalError=window
            )
    out = dict(
        phase=phase,
        source=digest(source_file),
        lock=digest(LOCK),
        choice=selected,
        checks=validation,
    )
    path = HERE / f"pooled-{phase}.json"
    data = (json.dumps(out, allow_nan=False, separators=(",", ":")) + "\n").encode()
    if path.exists():
        require(path.read_bytes() == data, "pooled record differs")
    else:
        with path.open("xb") as fp:
            fp.write(data)
    print(phase, "verified", len(REPORTS) * 3 * len(NAMES), "model summaries")


if __name__ == "__main__":
    run(sys.argv[1])
