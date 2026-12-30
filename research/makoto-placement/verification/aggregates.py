"""Standard-library consistency checks on the study's published summary tables."""

from collections import Counter
from functools import lru_cache
from itertools import combinations_with_replacement
from math import factorial, fsum, prod
import json

CONTROLS = (
    "Soon",
    "priorRidge",
    "priorCart",
    "oldRidge",
    "oldCart",
    "oldMakoto",
    "halfMakoto",
    "adaptiveRegional",
    "adaptiveDirect",
    "sequence-half-ridge",
    "sequence-half-cart",
)
COMPARISONS = ("Soon", "halfMakoto", "adaptiveRegional", "sequence", "ridge", "cart")


def require(ok, detail):
    if not ok:
        raise ValueError(detail)


def close(x, y, limit=1e-6):
    require(abs(x - y) <= limit, (x, y, limit))


@lru_cache(maxsize=1)
def counts(n):
    rows = []
    for pattern in combinations_with_replacement(range(n), n):
        count = Counter(pattern)
        ways = factorial(n) // prod(factorial(v) for v in count.values())
        rows.append((tuple(count.items()), ways))
    require(sum(k for _, k in rows) == n**n, "Resample count")
    return rows


def interval(blocks, i, j):
    """Paired per-event changes, weighted by permutation counts of multisets."""
    n = len(blocks)
    draws = []
    for pattern, weight in counts(n):
        diff = fsum(c * (blocks[k][i] - blocks[k][j]) for k, c in pattern)
        events = sum(c * blocks[k][0] for k, c in pattern)
        draws.append((diff / events, weight))
    draws.sort()

    def at(rank):
        for value, size in draws:
            if rank < size:
                return value
            rank -= size
        raise IndexError(rank)

    def bound(num):
        idx, frac = divmod(num * (n**n - 1), 40)
        return at(idx) + (at(idx + 1) - at(idx)) * frac / 40

    return (bound(1), bound(39))


def companion(record, z, chosen):
    bands = z["bands"]
    require(
        len(bands) == 10 and sum(row[0] for row in bands) == record["cells"],
        "Cell totals",
    )
    require(sum(row[2] for row in bands) == record["occupied"], "Occupied totals")
    close(fsum(row[1] for row in bands), z["expectedOccupied"])
    require(0 <= z["expectedOccupied"] <= z["expected"] + 1e-6, "Expected occupied")
    require(z["binary"] <= 0 and z["brier"] >= 0, "Probability scores")
    close(z["binary"] * record["occupied"], z["binaryTotal"])
    close(z["brier"] - chosen["brier"], z["brierSaved"], 1e-9)
    close(chosen["binary"] - z["binary"], z["logGain"], 1e-9)
    ev, active = record["events"], record["occupied"]
    missed = [ev, active]
    for k in (130, 1304, 6520):
        event, cells = z["misses"][str(k)], z["occupiedMisses"][str(k)]
        require(0 <= cells <= event <= missed[0] and cells <= missed[1], "Misses")
        require(missed[0] - event >= missed[1] - cells, "Nested capture")
        require(active - cells <= k * record["issues"], "Capture limit")
        missed = [event, cells]


def totals(record, prev, labels, phase):
    for k in ("cells", "events", "occupied", "issues"):
        require(record[k] == prev[k], k)
    require(record["cells"] == 130392 * record["issues"], "Grid")
    require(0 < record["occupied"] <= record["events"], "Observed")
    methods = record["methods"]
    require(set(methods) == set(labels), "Missing models")
    yrs = record["years"]
    expected_years = range(2014, 2026) if phase == "replay" else (2026,)
    require(set(yrs) == set(map(str, expected_years)), "Years")
    for key in ("events", "issues"):
        require(sum(v[key] for v in yrs.values()) == record[key], key)
    blocks = record["windows"]
    require(len(blocks) == (6 if phase == "replay" else 1), "Blocks")
    require(all(len(r) == len(labels) + 1 for r in blocks), "Block methods")
    for q, block in enumerate(blocks):
        year = expected_years[0] + 2 * q
        pair = [yrs[k] for k in (str(year), str(year + 1)) if k in yrs]
        require(sum(v["events"] for v in pair) == block[0], "Block observations")
        for i, name in enumerate(labels, 1):
            close(fsum(v["events"] * v["gains"][name] for v in pair), block[i])
    base = methods["Soon"]
    target = methods["makoto"]
    column = labels.index("makoto") + 1
    n = record["events"]
    for i, name in enumerate(labels, 1):
        m = methods[name]
        if name in CONTROLS or name == "sequence":
            prior = prev["methods"][
                "sequence-half-makoto" if name == "sequence" else name
            ]
            for k in ("expected", "gain", "first", "repeat", "score"):
                close(m[k], prior[k])
        if name not in CONTROLS:
            close(m["expected"], methods["sequence"]["expected"], 1e-9)
            companion(record, m, target)
        close(fsum(w[i] for w in blocks), n * m["gain"])
        close(m["score"] - base["score"], n * m["gain"])
        close(
            m["first"] + m["repeat"] + base["expected"] - m["expected"], n * m["gain"]
        )
        close(m["change"], target["gain"] - m["gain"], 1e-9)
        won = sum(
            year["gains"]["makoto"] > year["gains"][name] for year in yrs.values()
        )
        require(won == m["yearsWon"], "Annual wins")
        require(
            m["minimumWithoutRegionQuarter"] <= m["omitBusiest"] + 1e-9
            and m["region"][0] <= m["region"][1],
            "Regions",
        )
        if len(blocks) > 1:
            for value, saved in zip(
                interval(blocks, column, i), m["window"], strict=True
            ):
                close(value, saved, 1e-9)
            minimum = min(
                (target["score"] - m["score"] - b[column] + b[i]) / (n - b[0])
                for b in blocks
            )
            close(minimum, m["minimumWithoutBlock"], 1e-9)
        else:
            require(
                m["window"] is None and m["minimumWithoutBlock"] is None, "Single block"
            )


def criteria(past, later):
    z = past["methods"]
    a, b = z["makoto"], z["sequence"]
    tests = dict(
        material=a["gain"] - b["gain"] >= 0.002,
        annual=b["yearsWon"] >= 8,
        omission=b["omitBusiest"] > 0,
        expected=0.95 * past["events"] <= a["expected"] <= 1.05 * past["events"],
        captureOne=a["misses"]["1304"] < b["misses"]["1304"],
        captureFive=a["misses"]["6520"] <= b["misses"]["6520"],
        brier=a["brier"] <= b["brier"],
        binary=a["binaryTotal"] >= b["binaryTotal"],
    )
    for model in COMPARISONS:
        tests[model + "Time"] = z[model]["window"][0] > 0
        tests[model + "Region"] = z[model]["region"][0] > 0
        tests[model + "Extension"] = (
            later["methods"]["makoto"]["gain"] > later["methods"][model]["gain"]
        )
    return dict(passed=all(tests.values()), tests=tests)


def verify(out, methods, clock):
    prior = out.parents[1] / "makoto-local" / "sequence" / "results"
    labels = (*CONTROLS, *methods)
    phases = {}
    for phase in ("replay", "extension"):
        rows = json.loads((out / f"{phase}.json").read_bytes())
        old = json.loads((prior / f"{phase}.json").read_bytes())
        require(set(rows) == {"1", "7", "30"}, "Horizons")
        for h, scenarios in rows.items():
            require(set(scenarios) == {"revised", "delayed"}, "Scenarios")
            for s, row in scenarios.items():
                totals(row, old[s][h], labels, phase)
                require(
                    row["issues"] == clock["bySchedule"][f"{phase}-{h}"]["issues"],
                    "Schedule",
                )
        phases[phase] = rows
    decision = json.loads((out / "verdict.json").read_bytes())
    details = {
        h: {s: criteria(r, phases["extension"][h][s]) for s, r in scenarios.items()}
        for h, scenarios in phases["replay"].items()
    }
    passed = {
        h: all(v["passed"] for v in modes.values()) for h, modes in details.items()
    }
    require(
        decision
        == dict(
            selected="makoto",
            order=list(labels),
            passed=passed,
            promote=all(passed.values()),
            details=details,
        ),
        "Promotion decision",
    )
    print(
        "Checked all 12 summary rows, prior totals, exact whole-block intervals and promotion tests."
    )
