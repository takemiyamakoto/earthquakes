"""Verify the 2026 monthly comparison from the portable result files."""

from datetime import date, timedelta
import hashlib
import json
from math import fsum, isclose, log
from pathlib import Path

HERE = Path(__file__).resolve().parent


def same(a, b):
    if not isclose(a, b, abs_tol=1e-8, rel_tol=0):
        raise ArithmeticError((a, b))


def run():
    data = json.loads((HERE / "results.json").read_text())
    assert __debug__ and data["choice"] == "halfMakoto" and data["days"] == 30
    assert (
        hashlib.sha256((HERE / "PLAN.md").read_bytes()).hexdigest()
        == (HERE / "PLAN.sha256").read_text().split()[0]
    )
    assert (
        hashlib.sha256((HERE.parent / "results/choice.json").read_bytes()).hexdigest()
        == data["seal"]
    )
    published = json.loads((HERE.parent / "results/extension.json").read_text())["30"]
    for mode in ("revised", "delayed"):
        src = published[mode]["methods"]
        d = data[mode]
        assert d["maxError"] < 1e-7
        n = data["events"]
        assert n == 1839 == sum(r["events"] for r in d["rows"])
        rows = d["rows"]
        assert [r["issue"] for r in rows] == [
            str(date(2026, 1, 1) + timedelta(days=30 * j)) for j in range(11)
        ]
        cell = d["cell"]
        assert (
            cell["id"] == 49330
            and cell["issue"] == rows[9]["issue"]
            and cell["events"] == 12
        )
        m = cell["means"]
        same(m["blend"], m["oldMakoto"] ** 0.6 * m["priorRidge"] ** 0.4)
        assert cell["elevated"] == (cell["relativeToSteady"] > 3)
        totals = {k: fsum(r["gains"][k] for r in rows) for k in m}
        for k in totals:
            same(totals[k], n * src[k]["gain"])
        for ref in ("priorRidge", "oldRidge", "halfRidge", "oldMakoto", "blend"):
            x = d["comparisons"][ref]
            path = x["path"]
            assert (
                path[0] == ref
                and path[-1] == data["choice"]
                and len(set(path)) == len(path)
            )
            for a, b in zip(path, path[1:]):
                same(x["steps"][b], totals[b] - totals[a])
                same(x["cellSteps"][b], cell["events"] * log(m[b] / m[a]) + m[a] - m[b])
            gains = [r["gains"][path[-1]] - r["gains"][ref] for r in rows]
            same(x["total"], n * src[ref]["change"])
            same(x["total"], fsum(gains))
            same(x["total"], fsum(x["steps"].values()))
            same(x["perEvent"], x["total"] / n)
            assert x["positiveIssues"] == sum(g > 0 for g in gains)
            cases = {
                "omitSeptember": 9,
                "omitMostInfluential": max(range(11), key=lambda i: abs(gains[i])),
                "omitLargestWin": gains.index(max(gains)),
                "omitLargestLoss": gains.index(min(gains)),
                "omitCell": None,
            }
            for variant, j in cases.items():
                r = x[variant]
                group = rows[j] if j is not None else cell
                value = gains[j] if j is not None else fsum(x["cellSteps"].values())
                assert r["issue"] == group["issue"] and r["events"] == group["events"]
                same(r["contribution"], value)
                same(r["remainingTotal"], x["total"] - value)
                same(
                    r["remainingPerEvent"], r["remainingTotal"] / (n - group["events"])
                )
    print(
        "Verified all eleven 30-day issues in both scenarios, component gains, focal cell and omissions."
    )


if __name__ == "__main__":
    run()
