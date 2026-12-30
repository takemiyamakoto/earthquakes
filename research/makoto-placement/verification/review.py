"""Lightweight integrity and threshold checks for the recorded independent audit."""

import hashlib
import json
from pathlib import Path

HERE = Path(__file__).resolve().parent
OUT = HERE.parent / "results"
INPUTS = (
    "choice.json",
    "replay.json",
    "extension.json",
    *(f"fits/{year}.json" for year in range(2014, 2027, 2)),
)
METHODS = ["sequence", "ridge", "cart", "makoto", "isotropic", "noSmall", "rotated"]
GEOMETRY = dict(
    centerDistance=1e-7, alignment=1e-8, effectiveQuarters=1e-8, weight=1e-8
)
ERRORS = dict(
    factors=1e-8,
    groupError=1e-9,
    rateError=1e-9,
    world=1e-9,
    count=1e-6,
    regions=1e-6,
    binary=1e-6,
    bands=1e-6,
)


def require(ok, why):
    if not ok:
        raise ValueError(why)


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def sources():
    expected = (HERE / "PLAN.sha256").read_text().split()[0]
    require(digest(HERE / "PLAN.md") == expected, "Audit plan changed")
    require(
        all((OUT / name).is_file() for name in INPUTS),
        "Require the main lock and both completed phases",
    )
    return dict(plan=expected, **{name: digest(OUT / name) for name in INPUTS})


def check_fits():
    lock = json.loads((OUT / "choice.json").read_bytes())["state"]
    require(
        lock["selected"] == "makoto" and lock["training"] == [2012, 2013], "Main choice"
    )
    require(lock["methods"] == METHODS[1:], "Correction methods")
    prefix = "research/makoto-placement/"
    for name in (
        "PLAN.md",
        "PLAN.sha256",
        "SETTINGS.md",
        "allocation.py",
        "neighbors.py",
        "learn_place.py",
        "results/fits/2014.json",
    ):
        require(lock["digests"][prefix + name] == digest(HERE.parent / name), name)
    prev = None
    for year in range(2014, 2027, 2):
        f = json.loads((OUT / f"fits/{year}.json").read_bytes())
        require((f["through"], f["year"]) == (year - 1, year), "Fit dates")
        require(
            len(f["fields"]) == 14 and f["cells"] >= 2 * f["groups"] > 0,
            "Informative groups",
        )
        if prev:
            require(
                all(f[k] > prev[k] for k in ["events", "groups", "cells"]),
                "Expanding archive",
            )
        for name, omit in (("full", None), ("noSmall", 11), ("isotropic", 10)):
            fit = f[name]
            require(fit["omit"] == omit and len(fit["beta"]) == 14, name)
            axes = [group for group in f["full"]["axes"] if omit not in group]
            require(
                fit["axes"] == axes and len(axes) == len(fit["rules"]), "Removed axes"
            )
        prev = f


def validate(z):
    require(z["inputs"] == sources(), "Inputs changed")
    check_fits()
    require(z["models"] == METHODS and z["cells"] == 130392, "Coverage")
    keys = {(year, h, s) for year in (2014, 2026) for h in (1, 7, 30) for s in (0, 1)}
    require(set(z["geometry"]) == {f"{year}-{s}" for year, _, s in keys}, "Origins")
    for q in z["geometry"].values():
        require(0 < q["origins"] <= q["links"] and q["smaller"] >= 0, "Links")
        for term, tolerance in GEOMETRY.items():
            require(0 <= q[term] <= tolerance, term)
    for r in z["issues"]:
        year, h, s = r["year"], r["horizon"], r["mode"]
        keys.remove((year, h, s))
        geo = z["geometry"][f"{year}-{s}"]
        require(0 < r["groups"] <= geo["origins"], "Groups")
        require(
            r["groups"] <= r["assigned"] <= min(geo["links"], z["cells"]), "Assigned"
        )
        require(0 <= r["assignedEvents"] <= r["events"], "Events")
        for term, tolerance in ERRORS.items():
            require(0 <= r[term] <= tolerance, term)
    require(not keys, "Missing issues")
    clock = z["clock"]
    count = clock["dailyIssuePairs"]
    require(clock["midnights"] == clock["latitudeDisagreements"] == 0, "Origin times")
    require(
        0
        <= clock["originsAffected"]
        <= clock["magnitudeDisagreements"]
        <= clock["rows"],
        "Rounding",
    )
    daily = [v for k, v in clock["bySchedule"].items() if k.endswith("-1")]
    for k in ["size", "gate"]:
        require(sum(q[k] for q in daily) == count[k], k)
    require(sum(q["pairs"] for q in daily) == sum(count.values()), "Pairs")
    for q in clock["bySchedule"].values():
        require(q["affected"] <= q["gate"] + q["size"] <= q["pairs"], "Affected pairs")
        require(q["affected"] <= q["issues"], "Affected dates")


def discrete(z):
    def omit(row, errors):
        return {k: v for k, v in row.items() if k not in errors}

    return dict(
        z,
        geometry={k: omit(v, GEOMETRY) for k, v in z["geometry"].items()},
        issues=[omit(v, ERRORS) for v in z["issues"]],
    )


def summary(z):
    rows = z["issues"]
    count = len(rows) * len(METHODS)
    peak = max(r["rateError"] for r in rows)
    score = max(r[k] for r in rows for k in ("count", "binary", "regions", "bands"))
    return (
        f"{count} complete grids across two opening dates, {count * z['cells']:,} means. "
        f"Maximum differences {peak:.3g} in means, {score:.3g} in scores or bands."
    )


if __name__ == "__main__":
    import aggregates

    z = json.loads((HERE / "verified.json").read_text())
    validate(z)
    aggregates.verify(OUT, METHODS, z["clock"])
    print(summary(z))
