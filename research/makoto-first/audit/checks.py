"""Portable integrity checks for the compact audit and published score summaries."""

from pathlib import Path
from math import fsum, isclose
import hashlib
import json

HERE = Path(__file__).resolve().parent
OUT = HERE.parent / "results"
SEAL = "a809b93e337214debb233e9a5d971168d8bd35b4378173371bd0e9936e639ab4"
PERIOD = {
    "dev": (2010, 2012),
    "replay": (2014, 2016, 2018, 2020, 2022, 2024),
    "extension": (2026,),
}
MODES = ("revised", "delayed")
HORIZONS = ("1", "7", "30")
N = 130392


def load(path):
    return json.loads(path.read_text())


def same(x, y):
    if not isclose(x, y, abs_tol=1.0e-7, rel_tol=0):
        raise ArithmeticError((x, y))


def check_scores(record, order, opt, metrics):
    d = record["methods"]
    n = record["events"]
    occ = record["occupied"]
    assert record["cells"] == record["issues"] * N
    assert tuple(d) == tuple(order) and len(d) == 25
    for k in ("events", "occupied", "issues"):
        assert record[k] == metrics[k]
    assert metrics["maxRebuildError"] < 1e-7 and metrics["maxPriorError"] < 1e-7
    winner = d[opt + "Makoto"]
    years = record["years"].values()
    assert sum(y["events"] for y in years) == n
    assert sum(y["occupied"] for y in years) == occ
    assert sum(g[0] for g in record["windows"]) == n
    assert sum(g[0] for g in record["sectors"]) == n
    for j, key in enumerate(order):
        v = d[key]
        assert 0 <= v["misses"] <= n and 0 <= v["occupiedMisses"] <= occ
        assert len(v["bands"]) == 10
        size, p, z = zip(*v["bands"], strict=True)
        assert sum(size) == record["cells"] and sum(z) == occ
        same(fsum(p), v["occupied"])
        same(fsum(abs(a - b) for a, b in zip(p, z, strict=True)), v["bandError"] * occ)
        same(v["score"] - d["Soon"]["score"], v["gain"] * n)
        same(v["gain"], v["rate"] + v["placement"])
        same(winner["gain"] - v["gain"], v["change"])
        same(winner["log"] - v["log"], v["logGain"] * occ)
        same(v["brier"] - winner["brier"], v["brierSaved"])
        same(
            fsum(year["binary"][j] * year["occupied"] for year in years),
            v["logGain"] * occ,
        )
        if j < 17:
            same(
                fsum(year["gains"][j] * year["events"] for year in years), v["gain"] * n
            )
            for k in ("sectors", "windows"):
                same(fsum(g[j + 1] for g in record[k]), v["gain"] * n)
        else:
            parent = d[("half" if j < 21 else "full") + "Makoto"]
            for k in ("gain", "expected", "misses", "occupiedMisses", "score"):
                same(v[k], parent[k])


def run():
    assert __debug__
    assert hashlib.sha256((OUT / "choice.json").read_bytes()).hexdigest() == SEAL
    assert (
        hashlib.sha256((HERE / "PLAN.md").read_bytes()).hexdigest()
        == (HERE / "PLAN.sha256").read_text().split()[0]
    )
    lock = load(OUT / "choice.json")
    verdict = load(OUT / "verdict.json")
    opt = lock["choice"]
    assert opt == verdict["choice"]
    issue_count = 0
    total = 0
    largest = 0
    for phase, period in PERIOD.items():
        rows = load(HERE / f"{phase}-issues.json")
        assert [(r["year"], str(r["days"])) for r in rows] == [
            (y, h) for y in period for h in HORIZONS
        ]
        for r in rows:
            assert 0 <= r["capped"] <= 4 * N
            assert r["maxTableError"] < 1e-11 and r["maxScoreError"] < 1e-7
            largest = max(largest, r["maxScoreError"])
        issue_count += len(rows) * 2
        p = load(OUT / f"{phase}.json")
        audit = load(HERE / f"{phase}-aggregate.json")
        assert audit["seal"] == SEAL and audit["choice"] == opt
        for h in HORIZONS:
            d = audit["days"][h]
            assert d["maxAccountingError"] < 1e-7
            for mode in MODES:
                check_scores(p[h][mode], verdict["order"], opt, d[mode])
                total += d[mode]["issues"]
        if phase == "dev":

            def gains(level):
                return [
                    p[h][mode]["methods"][level + "Makoto"]["gain"]
                    for h in HORIZONS
                    for mode in MODES
                ]

            for level in ("half", "full"):
                for x, y in zip(gains(level), lock["gains"][level], strict=True):
                    same(x, y)
            assert opt == max(("half", "full"), key=lambda level: min(gains(level)))
        if phase == "extension":
            assert audit["passed"] == verdict["passed"]
    print(
        f"Verified {total:,} issue and scenario combinations, including {issue_count} full-grid reconstructions at block starts. Maximum reconstruction difference {largest:.3g}."
    )


if __name__ == "__main__":
    run()
