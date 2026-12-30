"""Verify the portable forecast panel and the published summaries without NumPy."""

from datetime import date, timedelta
from pathlib import Path
from math import fsum, isclose, log, log1p
import json
import hashlib

HERE = Path(__file__).resolve().parent
SEAL = "347879d155f8641855391e51553e8f4bed34a2624117fbf41fd3b997546ce169"
METHODS = (
    "soonPoisson",
    "soon",
    "oldProduct",
    "statePoisson",
    "stateProduct",
    "ridge",
    "cart",
    "makoto",
)
PHASES = ("dev", "replay", "extension")
MODES = ("revised", "delayed")


def read(file):
    return json.loads((HERE / file).read_text())


def digest(file):
    return hashlib.sha256((HERE / file).read_bytes()).hexdigest()


def same(x, y, tol=1.0e-7):
    if not isclose(x, y, abs_tol=tol, rel_tol=0):
        raise ArithmeticError((x, y))


def check_seal():
    assert __debug__ and digest("lock.json") == SEAL
    for file in ("PLAN.sha256", "VERIFY.sha256"):
        for r in (HERE / file).read_text().splitlines():
            expected, path = r.split()
            assert digest(path) == expected
    lock = read("lock.json")
    assert lock["choice"] == "makoto"
    prefix = "research/makoto-local/neighborhood/"
    for file, value in lock["digests"].items():
        if file.startswith(prefix):
            assert digest(file.removeprefix(prefix)) == value
    for y in range(2012, 2028, 2):
        data = read(f"fits/{y}.json")
        assert data["task"] == "neighborhood" and data["year"] == y
        assert data["trainingBlocks"] == list(range(2010, y, 2))
        assert len(data["groups"]) == len(data["rules"]) == 5
        for k in ("cart", "makoto"):
            assert len(data[k]["remove"]) == len(data["beta"]) and data[k]["alpha"]


def summary(d, q, issues):
    assert d["queries"] == q * issues and d["issues"] == issues
    assert 0 < d["occupied"] <= min(d["queries"], d["incidences"])
    assert 0 < d["acceptedDraws"] <= 2000
    assert tuple(d["methods"]) == METHODS
    chosen = d["methods"]["makoto"]
    for k, v in d["methods"].items():
        size, p, n = zip(*v["bands"], strict=True)
        assert sum(size) == q * issues and sum(n) == d["occupied"]
        assert all(0 <= x <= a and 0 <= z <= a for a, x, z in v["bands"])
        assert v["binary"] <= 0 and v["brier"] >= 0
        same(fsum(p), v["expected"])
        same(fsum(abs(x - z) for x, z in zip(p, n, strict=True)) / sum(n), v["error"])
        same(chosen["binary"] - v["binary"], v["logGain"])
        same(v["brier"] - chosen["brier"], v["brierGain"])
        for s in ("brierRange", "logRange"):
            assert v[s][0] <= v[s][1]
            if k == "makoto":
                assert v[s] == [0, 0]


def panel(data, stats, h):
    days = int(h)
    dates = [
        str(date(2026, 1, 1) + timedelta(days=d))
        for d in range(0, 355 - days + 1, days)
    ]
    row = data["horizons"][h]
    assert row["dates"] == dates and len(row["counts"]) == len(dates)
    assert all(len(z) == 24 for z in row["counts"])
    n = [v for z in row["counts"] for v in z]
    assert all(isinstance(v, int) and v >= 0 for v in n)
    for mode in MODES:
        r = stats["cities"][mode]
        assert sum(n) == r["incidences"]
        assert sum(x > 0 for x in n) == r["occupied"]
        assert len(row[mode]) == len(dates)
        assert all(len(z) == 24 for z in row[mode])
        values = [v for z in row[mode] for v in z]
        assert all(len(v) == 8 and all(0 < x <= 1 for x in v) for v in values)
        for k, name in enumerate(METHODS):
            expected = r["methods"][name]
            p = [z[k] for z in values]
            b = (
                fsum((v - (y > 0)) ** 2 for v, y in zip(p, n, strict=True))
                * 1e6
                / len(n)
            )
            binary = (
                fsum(log(v) if y else log1p(-v) for v, y in zip(p, n, strict=True))
                / r["occupied"]
            )
            # The viewer stores eight significant digits. The primary scores
            # use the full working precision recorded by the batch calculation.
            same(expected["brier"], b, 0.001)
            same(expected["binary"], binary, 1.0e-6)
            same(expected["expected"], fsum(p), 1.0e-5)


def run():
    check_seal()
    results = {k: read(f"{k}.json") for k in PHASES}
    offline = read("panel.json")
    assert offline["cities"] == read("cities.json") and len(offline["cities"]) == 24
    assert offline["radiusKm"] == 150 and tuple(offline["methods"]) == METHODS
    for phase, d in results.items():
        assert d["globalQueries"] == 8192 and d["cities"] == 24 and d["radiusKm"] == 150
        assert d["maxParentError"] < 1e-7
        years = {"dev": (2012,), "replay": range(2014, 2026, 2), "extension": (2026,)}[
            phase
        ]
        for h in ("1", "7", "30"):
            issues = sum(
                (min(date(y + 2, 1, 1), date(2026, 12, 22)) - date(y, 1, 1)).days
                // int(h)
                for y in years
            )
            for group, q in (("global", 8192), ("cities", 24)):
                variants = d["days"][h][group]
                for mode in MODES:
                    summary(variants[mode], q, issues)
                for key in ("issues", "incidences", "occupied", "queries", "quarters"):
                    assert variants["revised"][key] == variants["delayed"][key]
    for h in ("1", "7", "30"):
        report = results["extension"]["days"][h]
        panel(offline, report, h)
        decision = results["extension"]["decision"][h]
        ok = True
        for mode in MODES:
            main = results["replay"]["days"][h]["global"][mode]["methods"]
            ext = report["global"][mode]["methods"]
            for key in METHODS[:-1]:
                passed = all(
                    main[key][s + "Range"][0] > 0
                    and main[key][s + "Gain"] > 0
                    and ext[key][s + "Gain"] > 0
                    for s in ("brier", "log")
                )
                assert decision["against"][mode][key] == passed
                ok &= passed
        assert decision["robust"] == ok
    print(
        "Verified neighborhood summaries and 159,744 probabilities on 9,984 city-issues."
    )


if __name__ == "__main__":
    run()
