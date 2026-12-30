"""Check the compact evidence using only Python's standard library."""

import datetime as dt
import hashlib
import json
import math
from pathlib import Path

HERE = Path(__file__).resolve().parent
N = 130392
TERMS = ("firstLog", "repeatLog", "exposure")


def same(left, right, tol=1e-7):
    if not math.isclose(left, right, rel_tol=0, abs_tol=tol):
        raise ArithmeticError((left, right))


def load(name):
    return json.loads((HERE / name).read_text())


def influences(v, ref, n):
    g = v["total"]["gain"]
    rows = v["issues"]
    for tag, func in (("worst", min), ("best", max)):
        q = v["influences"][tag]
        cell = q["cell"]
        issue = q["issue"]
        row = func(rows, key=lambda x: x[3])
        same(row[3], issue["change"])
        same(row[1], issue["events"])
        assert issue["issue"] == str(dt.date(1970, 1, 1) + dt.timedelta(days=row[0]))
        assert abs(cell["lat"]) <= 90 and abs(cell["lon"]) <= 180
        m0 = cell["values"][ref][0]
        m1 = cell["values"]["makoto"][0]
        for mean, p in cell["values"].values():
            assert 0 < p <= min(1, mean)
        same(cell["change"], cell["n"] * math.log(m1 / m0) + m0 - m1, 1e-10)
        near = cell["nearby"]
        assert near["events"] >= cell["n"]
        for k, d in ((cell["n"], cell), (near["events"], near)):
            value = cell["withoutCell"] if d is cell else cell["withoutNeighborhood"]
            same((g - d["change"]) / (n - k), value, 1e-10)
        for name in ("issue", "region", "regionIssue"):
            t = q[name]
            same((g - t["change"]) / (n - t["events"]), t["omit"], 1e-10)


def comparison(v, fields, d, ref):
    rows = v["issues"]
    n = d["events"]
    days = [r[0] for r in rows]
    assert len(days) == d["issues"] and all(a + 30 <= b for a, b in zip(days, days[1:]))
    epoch = dt.date(1970, 1, 1)
    assert str(epoch + dt.timedelta(days=days[0])) == d["start"]
    assert str(epoch + dt.timedelta(days=days[-1] + 30)) == d["endExclusive"]
    for i, key in enumerate(fields[1:], 1):
        x = d if key in ("events", "occupied") else v["total"]
        same(math.fsum(row[i] for row in rows), x[key])
    same(v["gainPerEvent"] * n, v["total"]["gain"])
    assert sum(r[3] > 0 for r in rows) == v["positiveIssues"]
    assert sum(r[9] > 0 for r in rows) == v["positiveOccupancyIssues"]
    for r in rows:
        same(sum(r[4:7]), r[3])
        same(sum(r[7:9]), r[3])
    for key in ("windows", "annual"):
        same(sum(b["events"] for b in v[key].values()), n)
        same(math.fsum(b["gain"] for b in v[key].values()), v["total"]["gain"])
    for members in (
        ("dynamic", "fixed"),
        ("below0.001", "0.001to0.01", "0.01to0.1", "0.1to1", "atLeast1"),
    ):
        for key in (
            "events",
            "occupied",
            "cellIssues",
            "gain",
            "binary",
            "conditional",
            *TERMS,
        ):
            t = d if key in d else v["total"]
            same(math.fsum(v["strata"][k][key] for k in members), t[key])
    if "influences" in v:
        influences(v, ref, n)


def bridge(v, d, name):
    rows = ("zero", "one", "twoToFour", "fiveToNine", "tenPlus")
    for k, x in v["total"].items():
        same(math.fsum(v[r][k] for r in rows), x)
    for r in (*rows, "total"):
        t = v[r]
        same(
            t["count"],
            math.fsum(
                t[k]
                for k in (
                    "binary",
                    "repeatProbability",
                    "positiveMean",
                    "exposure",
                    "minusEmptyBinary",
                )
            ),
        )
    t = v["total"]
    same(t["size"], d["cellIssues"])
    same(t["events"], d["events"])
    same(t["size"] - v["zero"]["size"], d["occupied"])
    s = (
        d["comparisons"]["prior"]["total"]
        if name == "priorToMakoto"
        else d["steps"]["matched" if name == "anchorToMatched" else "makoto"]
    )
    same(t["count"], s["gain"])
    same(t["binary"], s["binary"])
    if name != "priorToMakoto":
        for k, r in v["cross"].items():
            same(math.fsum(r.values()), s[k])
        for term in TERMS:
            same(math.fsum(r[term] for r in v["cross"].values()), s[term])


def run():
    assert __debug__
    for stem in ("PLAN", "BRIDGE"):
        expected = (HERE / f"{stem}.sha256").read_text().split()[0]
        assert (
            expected == hashlib.sha256((HERE / f"{stem}.md").read_bytes()).hexdigest()
        )
    data = load("results.json")
    extra = load("bridge.json")
    for period, counts in (
        ("replay", (144, 20550, 15195)),
        ("extension", (11, 1839, 1305)),
    ):
        for mode in ("revised", "delayed"):
            d = data[period][mode]
            assert (d["issues"], d["events"], d["occupied"]) == counts
            assert d["cellIssues"] == N * d["issues"]
            assert max(d["maxSummaryError"], d["maxLedgerError"]) < 1e-7
            for m in d["models"].values():
                assert len(m["bands"]) == 10
                sizes, p, z = zip(*m["bands"], strict=True)
                same(sum(sizes), d["cellIssues"])
                same(sum(p), m["expectedOccupied"])
                same(sum(z), d["occupied"])
                same(
                    math.fsum(abs(a - b) for a, b in zip(p, z, strict=True)) / sum(z),
                    m["error"],
                )
            for before, after in zip(data["path"], data["path"][1:]):
                s = d["steps"][after]
                for key, k in (
                    ("gain", "countScore"),
                    ("binary", "binary"),
                    ("conditional", "conditional"),
                ):
                    same(s[key], d["models"][after][k] - d["models"][before][k])
                same(s["gain"], s["world"] + s["placement"])
                same(s["gain"], math.fsum(s[k] for k in TERMS))
            for ref in ("prior", "matched"):
                comparison(d["comparisons"][ref], data["issueColumns"], d, ref)
            for name in ("priorToMakoto", "matchedToMakoto", "anchorToMatched"):
                bridge(extra[period][mode][name], d, name)
    print("Verified arithmetic for 155 monthly issues in two reporting scenarios.")


if __name__ == "__main__":
    run()
