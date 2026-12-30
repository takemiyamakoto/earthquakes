"""Portable aggregation and prior comparisons. Requires only Python 3.12."""

from pathlib import Path
import hashlib
import json
import math
import sys

HERE = Path(__file__).resolve().parent
STUDY = HERE.parent
NAMES = ("oldMakoto", "halfMarkRidge", "halfMarkCart", "halfMakoto")
GROUPS = ("rare", "middle", "high")
MODES = ("revised", "delayed")
PERIODS = {"replay": range(2014, 2026, 2), "extension": [2026]}


def read(path):
    return json.loads(path.read_bytes())


def check(ok, detail):
    if not ok:
        raise ValueError(detail)


def match(x, y):
    check(math.isclose(x, y, abs_tol=1e-7, rel_tol=0.0), (x, y))
    return abs(x - y)


def paired(values, n, z):
    base = values["halfMakoto"]
    return {
        name: [
            (expected["sse"] - base["sse"]) * 1e6 / n,
            (base["log"] - expected["log"]) / z,
        ]
        for name, expected in values.items()
        if name != "halfMakoto"
    }


def totals(rows, main, prior):
    n, z = main["cells"], main["occupied"]
    groups = {}
    errors = []
    for j, group in enumerate(GROUPS):
        values = [math.fsum(block[j][i] for block in rows) for i in range(18)]
        methods = {
            name: dict(
                zip(
                    ("countMean", "probability", "sse", "log"),
                    values[2 + k * 4 : 6 + k * 4],
                    strict=True,
                )
            )
            for k, name in enumerate(NAMES)
        }
        original = prior[group]
        check(
            values[:2] == [original["cells"], original["occupied"]],
            "original membership",
        )
        errors.append(match(methods["oldMakoto"]["probability"], original["original"]))
        for other in NAMES[1:-1]:
            check(
                methods["halfMakoto"]["countMean"] == methods[other]["countMean"],
                "means changed",
            )
        groups[group] = dict(
            cells=int(values[0]),
            occupied=int(values[1]),
            methods=methods,
            gains=paired(methods, n, z),
        )
    check(sum(x["cells"] for x in groups.values()) == n, "cells")
    check(sum(x["occupied"] for x in groups.values()) == z, "outcomes")
    for name in NAMES:
        ref = main["methods"][name]

        def full(field):
            return math.fsum(x["methods"][name][field] for x in groups.values())

        for observed, expected in (
            (full("countMean"), ref["expected"]),
            (full("probability"), ref["occupied"]),
            (full("sse") * 1e6 / n, ref["brier"]),
            (full("log"), ref["log"]),
        ):
            errors.append(match(observed, expected))
    delta = {}
    for name in NAMES[:3]:
        ref = main["methods"][name]
        change = [
            math.fsum(x["gains"][name][i] for x in groups.values()) for i in range(2)
        ]
        errors.extend(
            [match(change[0], ref["brierSaved"]), match(change[1], ref["logGain"])]
        )
        delta[name] = change
    return dict(
        cells=n,
        occupied=z,
        issues=main["issues"],
        groups=groups,
        gains=delta,
        maxError=max(errors),
    )


def main():
    raw = read(HERE / "blocks.json")
    plan = hashlib.sha256((HERE / "PLAN.md").read_bytes()).hexdigest()
    check(plan == raw["plan"] == (HERE / "PLAN.sha256").read_text().split()[0], "plan")
    check(raw["models"] == list(NAMES), "model order")
    checks = raw["blocks"]
    check(list(checks) == list(map(str, list(range(2014, 2026, 2)) + [2026])), "years")
    check(max(row["issueError"] for row in checks.values()) < 1e-7, "issue check")
    prior = read(STUDY / "calibration/tails.json")
    report = dict(plan=plan, metrics=["brierPerMillion", "natsPerOccupied"])
    for phase, years in PERIODS.items():
        target = read(STUDY / f"results/{phase}.json")["30"]
        report[phase] = {}
        for s, mode in enumerate(MODES):
            rows = [checks[str(y)]["rows"][s] for y in years]
            t = totals(rows, target[mode], prior[phase]["30"][mode]["makoto"])
            check(sum(checks[str(y)]["issues"] for y in years) == t["issues"], "issues")
            report[phase][mode] = t
            print(phase, mode, "max error", t["maxError"])
            for g, d in t["groups"].items():
                print(
                    g,
                    d["cells"],
                    d["occupied"],
                    *[f"{m['probability']:.4f}" for m in d["methods"].values()],
                    *[f"{v:+.6f}" for pair in d["gains"].values() for v in pair],
                )
    output = HERE / "groups.json"
    if sys.argv[1:] == ["create"] and not output.exists():
        with output.open("x") as f:
            json.dump(report, f, separators=(",", ":"), allow_nan=False)
            f.write("\n")
    check(read(output) == report, "summary mismatch")


if __name__ == "__main__":
    main()
