"""Verify the compact numerical records directly with Python's standard library."""

from functools import cache
from itertools import combinations_with_replacement
import hashlib
import json
from math import factorial, fsum, floor, isclose
from pathlib import Path

HERE = Path(__file__).resolve().parent
YEARS = tuple(range(2014, 2026, 2))
PHASES = (("replay", YEARS), ("extension", (2026,)))
NAMES = {
    "full": ("full", "full"),
    "intercept": ("intercept", "intercept"),
    "noForecast": ("noForecast", "full"),
    "noOutlook": ("noOutlook", "full"),
    "noReports": ("noReports", "full"),
    "noEngineered": ("noEngineered", "full"),
    "noSpatial": ("noSpatial", "intercept"),
    "noErrors": ("full", "noErrors"),
}


def require(ok, what):
    if not ok:
        raise ValueError(what)


def near(x, y):
    require(isclose(x, y, abs_tol=1e-10, rel_tol=1e-10), (x, y))


def read(path):
    return json.loads((HERE / path).read_bytes())


@cache
def multiplicities():
    weights = []
    for draw in combinations_with_replacement(range(6), 6):
        count = factorial(6)
        for j in range(6):
            count //= factorial(draw.count(j))
        weights.append((draw, count))
    require(sum(c for _, c in weights) == 6**6, "Incomplete enumeration")
    return weights


def bounds(x, n):
    # A draw's score divided by its own event count. Preserve all
    # permutations through exact multiplicities instead of listing them.
    ordered = sorted(
        (fsum(x[i] for i in draw) / sum(n[i] for i in draw), k)
        for draw, k in multiplicities()
    )

    def get(index):
        for v, m in ordered:
            if index < m:
                return v
            index -= m
        raise ValueError("Invalid order statistic")

    result = []
    for q in (0.025, 0.975):
        pos = (6**6 - 1) * q
        lo = floor(pos)
        result.append(get(lo) + (pos - lo) * (get(lo + 1) - get(lo)))
    return result


def check(record, values, counts):
    near(record["gain"], fsum(values) / sum(counts))
    require(record["wins"] == sum(v > 0 for v in values), "Window count differs")
    if len(values) == 1:
        require("interval" not in record, "Partial year with interval")
    else:
        for x, y in zip(record["interval"], bounds(values, counts), strict=True):
            near(x, y)


def audit():
    for stem in ("PLAN", "OUTLOOK", "CONTRAST", "FLAT", "INCREMENTS"):
        h = hashlib.sha256((HERE / (stem + ".md")).read_bytes()).hexdigest()
        require(h == (HERE / (stem + ".sha256")).read_text().split()[0], "Changed plan")
    attr, fit, flat, contrast = [
        read(k + ".json") for k in ("attribution", "refits", "flat", "contrast")
    ]
    increments = read("increments.json")
    errors = []
    for phase, years in PHASES:
        for h in (1, 7, 30):
            records = [read(f"fits/{h}-{y}.json") for y in years]
            additive = [b for b in attr["blocks"] if b["h"] == h and b["year"] in years]
            exposures = [r["n"] for r in records]
            require([b["year"] for b in additive] == list(years), "Block mismatch")
            for year, r, b in zip(years, records, additive, strict=True):
                require(
                    r["year"] == year and r["h"] == h and r["n"] == b["n"],
                    "Incorrect block",
                )
                for part in ("dynamic", "fixed"):
                    errors.append(r[part]["full"]["maxError"])
                    for subfit in r[part].values():
                        t = subfit["objective"]
                        require(
                            t == sorted(t) and len(t) <= 14, "Optimizer trace changed"
                        )
            for scenario in ("revised", "delayed"):
                row = attr[phase][str(h)][scenario]
                for metric in (
                    "ridge",
                    "mixed",
                    "totals",
                    "placement",
                    "first",
                    "repeat",
                    "penalty",
                ):
                    check(
                        row[metric], [b[scenario][metric] for b in additive], exposures
                    )
                full = row["ridge"]["gain"]
                near(full, row["dynamic"]["gain"] + row["fixed"]["gain"])
                near(full, row["totals"]["gain"] + row["placement"]["gain"])
                near(full, sum(row[k]["gain"] for k in ("first", "repeat", "penalty")))
                for part in ("dynamic", "fixed"):
                    q = row[part]
                    near(q["gain"], fsum(q["terms"]))
                    near(q["gain"], fsum(v["gain"] for v in q["groups"].values()))
                    check(q, [b[scenario][part]["gain"] for b in additive], exposures)
                    for name, cols in attr["groups"][part].items():
                        near(
                            q["groups"][name]["gain"],
                            fsum(q["terms"][j + 1] for j in cols),
                        )
                bins = contrast[phase][str(h)][scenario]
                near(
                    fsum(v["gain"] for v in bins.values()), row["dynamic"]["terms"][22]
                )
                records2 = [
                    b
                    for b in increments["blocks"]
                    if b["h"] == h and b["year"] in years
                ]
                for method, q in increments[phase][str(h)][scenario].items():
                    for section, keys in (
                        ("dynamic", ["dynamic"]),
                        ("fixed", ["fixed"]),
                        ("all", ["dynamic", "fixed"]),
                    ):
                        r = q[section]
                        for metric in ("gain", "alignment", "cost"):
                            vals = [
                                sum(v[scenario][part][method][metric] for part in keys)
                                for v in records2
                            ]
                            check(r[metric], vals, exposures)
                        near(
                            r["gain"]["gain"],
                            r["alignment"]["gain"] - r["cost"]["gain"],
                        )
                        require(r["cost"]["gain"] >= 0.0, "Negative exposure cost")
                    if method == "mixed":
                        near(q["all"]["gain"]["gain"], row["mixed"]["gain"] - full)
                by = fit[phase][str(h)][scenario]
                scores = {
                    k: [
                        r["dynamic"][d][scenario] + r["fixed"][f][scenario]
                        for r in records
                    ]
                    for k, (d, f) in NAMES.items()
                }
                near(by["full"]["vsSoon"]["gain"], full)
                for k, x in scores.items():
                    check(by[k]["vsSoon"], x, exposures)
                    check(
                        by[k]["fullMinus"],
                        [u - v for u, v in zip(scores["full"], x, strict=True)],
                        exposures,
                    )
                if h == 1:
                    flat_scores = []
                    for r, y, b in zip(records, years, additive, strict=True):
                        m = read(f"flat/1-{y}.json")
                        require(
                            m["year"] == y and m["lastBlock"] == y - 2, "Later history"
                        )
                        require(m["trace"] == sorted(m["trace"]), "Invalid flat fit")
                        flat_scores.append(m[scenario] + b[scenario]["fixed"]["gain"])
                    a = [b[scenario]["ridge"] for b in additive]
                    x = flat_scores
                    omit = [
                        r["dynamic"]["noOutlook"][scenario]
                        + b[scenario]["fixed"]["gain"]
                        for r, b in zip(records, additive, strict=True)
                    ]

                    def diff(u, v):
                        return [a - b for a, b in zip(u, v, strict=True)]

                    for k, v in (
                        ("folded", a),
                        ("flat", x),
                        ("omit", omit),
                        ("foldedMinusFlat", diff(a, x)),
                        ("flatMinusOmit", diff(x, omit)),
                        ("foldedMinusOmit", diff(a, omit)),
                    ):
                        check(flat[phase][scenario][k], v, exposures)
    require(len(errors) == 42 and max(errors) < 1e-7, "Full fit changed")
    print(
        "Audited",
        len(errors),
        "full fit matches, maximum coefficient difference",
        max(errors),
    )
    print("All horizon, period and scenario contrasts reconciled.")


if __name__ == "__main__":
    audit()
