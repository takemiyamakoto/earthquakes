"""Check the published quarterly totals and point contrasts using only Python 3."""

from pathlib import Path
import hashlib
import json
import math

HERE = Path(__file__).resolve().parent


def require(cond, detail):
    if not cond:
        raise ValueError(detail)


def close(a, b):
    require(math.isclose(a, b, abs_tol=1e-10, rel_tol=1e-10), f"Mismatch {a} and {b}")


def extract(rows):
    sums = [math.fsum(col) for col in zip(*rows, strict=True)]
    expected = sums[7::3]
    actual = sums[8::3]
    size = sum(sums[6::3])
    occupied = sum(actual)
    absolute = sum(abs(e - o) for e, o in zip(expected, actual, strict=True))
    return dict(
        cellIssues=size,
        occupied=occupied,
        logTotal=sums[1],
        brierPerMillion=sums[0] * 1.0e6 / size,
        bandError=absolute / occupied,
        high=sums[2:6],
    )


def verify():
    fingerprint = hashlib.sha256((HERE / "PLAN.md").read_bytes()).hexdigest()
    require(
        fingerprint == (HERE / "PLAN.sha256").read_text().split()[0], "Analysis plan"
    )
    a = json.loads((HERE / "quarters.json").read_text())
    report = json.loads((HERE / "results.json").read_text())
    seen = set()
    checks = 0
    for phase in ("dev", "replay", "extension"):
        info = report[phase]
        names = info["quarters"]
        require(not seen.intersection(names), "Repeated quarter")
        seen.update(names)
        require(
            info["events"] == sum(a["blocks"][q]["events"] for q in names),
            "Event count",
        )
        for key in ("Soon", "Deep", "delayed"):
            reference = None
            source = info[key]
            for j, name in enumerate(a["methods"][: 4 if key == "delayed" else 3]):
                model = source[name]
                norm = extract([a["blocks"][q][key][j] for q in names])
                for metric in ("cellIssues", "occupied"):
                    close(info[metric], norm[metric])
                for metric in ("logTotal", "brierPerMillion", "bandError"):
                    close(model[metric], norm[metric])
                n, mu, y, v = norm["high"]
                high = model["fixedHigh"]
                close(high["cells"], n)
                close(high["occupied"], y)
                if n:
                    close(high["forecast"], mu / n)
                    close(high["observed"], y / n)
                    close(high["brier"], v / n)
                if reference is None:
                    reference = norm
                else:
                    delta = model["improvement"]["estimate"]
                    close(
                        delta["brierPerMillion"],
                        reference["brierPerMillion"] - norm["brierPerMillion"],
                    )
                    close(
                        delta["logPerOccupied"],
                        (norm["logTotal"] - reference["logTotal"]) / info["occupied"],
                    )
                    close(
                        delta["bandError"], reference["bandError"] - norm["bandError"]
                    )
                checks += 1
    require(len(seen) == len(a["blocks"]) == 92, "Missing quarter")
    print(
        "Verified",
        checks,
        "occurrence summaries and their contrasts from",
        len(seen),
        "quarters.",
    )


if __name__ == "__main__":
    verify()
