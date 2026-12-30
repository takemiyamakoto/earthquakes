"""Portable numerical review and table generation. Uses the standard library."""

import hashlib
from itertools import combinations_with_replacement
import json
import math
from pathlib import Path
import sys

ROOT = Path(__file__).resolve().parent
PHASES = ("dev", "replay", "extension")
REPORTS = ("revised", "delayed")
SPANS = ("1", "7", "30")
KEY = "binaryMakoto"
CONTROLS = ("Soon", "oldMakoto", "halfMakoto", "anchor", "binaryRidge", "binaryCart")
TITLES = (
    "Soon",
    "Two-part",
    "Fifth",
    "Anchor",
    "Binary ridge",
    "Binary CART",
    "Binary Makoto",
)
MODELS = CONTROLS + (KEY,)


def read(name):
    return json.loads((ROOT / name).read_bytes())


def sha(name):
    return hashlib.sha256((ROOT / name).read_bytes()).hexdigest()


def check(ok, message):
    if not ok:
        raise ValueError(message)


def equal(x, y):
    if isinstance(x, (tuple, list)):
        for a, b in zip(x, y, strict=True):
            equal(a, b)
    else:
        check(abs(x - y) < 1e-7, (x, y))


def audit_lock():
    for file in ("PLAN.sha256", "lock.sha256"):
        value, path = (ROOT / file).read_text().split()
        check(sha(path) == value, path)
    for file, value in read("lock.json")["files"].items():
        check(sha(file) == value, file)


def summed(rows):
    return list(map(math.fsum, zip(*rows, strict=True)))


def bootstrap():
    # Verify all two-year draws using their 462 unordered compositions.
    runs = []
    for pick in combinations_with_replacement(range(6), 6):
        freq = [pick.count(j) for j in range(6)]
        mult = 720 // math.prod(math.factorial(v) for v in freq)
        runs.append((pick, mult))
    check(len(runs) == 462 and sum(t for _, t in runs) == 46656, "weights")
    return runs


def bounds(value):
    ordered = sorted(value)

    def at(rank):
        for val, count in ordered:
            if rank < count:
                return val
            rank -= count
        raise ValueError("rank")

    def quantile(q):
        pos = q * (46656 - 1)
        k = int(pos)
        return at(k) + (pos - k) * (at(k + 1) - at(k))

    return [quantile(0.025), quantile(0.975)]


def gains(table):
    n, z, sse, ll = table
    return [sse * 1e6 / n, ll / z]


def paired(yearly, den, j, target, draws):
    rows = [
        [n, z, t[j][0] - t[-1][0], t[-1][1] - t[j][1]]
        for (n, z), t in zip(den, yearly, strict=True)
    ]
    equal(gains(summed(rows)), target["gain"])
    equal([sum(t[i] > 0 for t in rows) for i in (2, 3)], target["wins"])
    if draws:
        blocks = [summed(rows[i : i + 2]) for i in range(0, 12, 2)]
        scores = [
            (gains(summed(blocks[i] for i in trial)), freq) for trial, freq in draws
        ]
        for k in range(2):
            equal(bounds((v[k], f) for v, f in scores), target["block"][k])


def check_rows(raw, report, phase, draws):
    names = report["orderedModels"]
    check(tuple(names[-4:]) == MODELS[-4:] and tuple(raw["models"]) == MODELS, "order")
    check(len(set(names)) == len(names) == 29, "prior scores")
    inputs = raw["windows"]
    for key, block in inputs.items():
        y = int(key)
        if y > 2010:
            rec = read(f"fits/{y}.json")
            check(
                rec["year"] == y and rec["last"] == y - 2 and len(rec["rules"]) == 6,
                "fit clock",
            )
        for h, window in block.items():
            check(max(window["numpyError"], window["priorError"]) < 1e-7, "full check")
            check(
                [int(k) for k in window["annual"]] == list(range(y, min(2027, y + 2))),
                "cohort",
            )
    results = report["results"]
    for h in SPANS:
        r = results[h]
        years = [
            a
            for b in inputs.values()
            for t, a in b[h]["annual"].items()
            if int(t) >= 2012
        ]
        den = [[a["issues"] * 130392, a["occupied"]] for a in years]
        equal(den, r["annual"])
        n, z = summed(den)
        equal(
            [n, z, sum(a["events"] for a in years)],
            [r[k] for k in ("cells", "occupied", "events")],
        )
        for s, mode in enumerate(REPORTS):
            row = r[mode]
            yearly = row["annualScores"]
            for i, name in enumerate(MODELS):
                total = summed(v["totals"][s][i] for v in years)
                for v, q in zip(years, yearly, strict=True):
                    equal(v["totals"][s][i][:2], q[names.index(name)])
                m = row["models"][name]
                b = m["bands"]
                equal(total[5:35], [value for trip in b for value in trip])
                equal(total[35:44], [value for trip in m["high"] for value in trip])
                equal([n, z], [sum(t[k] for t in b) for k in (0, 2)])
                equal(total[44], m["fixedHigh"])
                equal(
                    total[:5],
                    [
                        m["brier"] * n / 1e6,
                        m["log"] * z,
                        m["aboveMean"],
                        m["occupiedHits"],
                        m["eventHits"],
                    ],
                )
                equal(sum(e for _, e, _ in b), m["expected"])
                equal(sum(abs(e - o) for _, e, o in b) / z, m["bandError"])
                equal(m["high"][1], b[-1])
                equal(m["high"][0], summed(b[-3:]))
                check(
                    m["occupiedHits"] <= z and m["eventHits"] <= r["events"], "capture"
                )
            equal(
                row["models"]["oldMakoto"]["fixedHigh"],
                row["models"]["oldMakoto"]["high"][1][1],
            )
            for j, name in enumerate(names[:-1]):
                paired(
                    yearly,
                    den,
                    j,
                    row["paired"][name],
                    draws if phase == "replay" else None,
                )
    return results


def passed(r, e):
    return all(
        r[s]["paired"][k]["wins"][0] >= 8
        and min(e[s]["paired"][k]["gain"]) > 0
        and all(v[0] > 0 for u in ("year", "block") for v in r[s]["paired"][k][u])
        for k in CONTROLS
        for s in REPORTS
    )


def main():
    audit_lock()
    summaries = {}
    draws = bootstrap()
    for p in PHASES:
        summary = read(p + "-scores.json")
        summaries[p] = check_rows(read(p + ".json"), summary, p, draws)
    for h in SPANS:
        check(
            passed(summaries["replay"][h], summaries["extension"][h])
            == summary["pass"][h],
            "decision",
        )
    print(
        "Verified 29 annual score series in 18 comparisons, all two-year intervals, calibration groups, top-area totals and decisions."
    )
    if sys.argv[1:] == ["create"] or (ROOT / "tables.md").exists():
        from occ_tables import render

        doc = render(summaries)
        p = ROOT / "tables.md"
        if not p.exists() and sys.argv[1:] == ["create"]:
            with p.open("x") as f:
                f.write(doc)
        check(p.read_text() == doc, "tables")


if __name__ == "__main__":
    main()
