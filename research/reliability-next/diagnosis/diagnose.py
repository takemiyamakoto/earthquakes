"""Post hoc CART minus Deep decomposition of the previous daily count study."""

# BLAS thread limits and the archived module path must precede imports.
# ruff: noqa: E402
import argparse
import csv
from concurrent.futures import ThreadPoolExecutor
from datetime import date, timedelta
import hashlib
import json
import math
import os
from pathlib import Path
import sys

for name in ("OPENBLAS_NUM_THREADS", "VECLIB_MAXIMUM_THREADS", "OMP_NUM_THREADS"):
    os.environ[name] = "1"
sys.dont_write_bytecode = True
HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parents[1] / "residual"))

import numpy as np
from delays import changes, table
from explain import ACTIVE, center
from independent import N, ROOT, RESULTS, SHOWCASE, daynum, quantize, require
from scenes import label
from study import read

sys.path.pop(0)

EPOCH = date(1970, 1, 1)
METHODS = ("ridge", "cart", "deep")
MODES = ("ordinary", "delayed")
CLOCK = {"ageH": [6, 24], "maxM": [5, 6, 7], "soon": [0.001, 0.01, 0.1, 1]}
DIRECTION = ("down", "same", "up")
TOL = 1e-7


def iso(t):
    return str(EPOCH + timedelta(days=int(t)))


def verify():
    require(
        hashlib.sha256((HERE / "PLAN.md").read_bytes()).hexdigest()
        == (HERE / "PLAN.sha256").read_text().split()[0],
        "Changed plan",
    )


def labels():
    out = {}
    for file in ("history", "catalog", "confirm-2026"):
        with (ROOT / f"data/{file}.csv").open() as f:
            for row in csv.DictReader(f):
                if row["time"] < "2014-01-01" or float(row["mag"]) < 5:
                    continue
                t = (date.fromisoformat(row["time"][:10]) - EPOCH).days
                require(t < daynum(2026, 12, 22), "Unexpected catalog end")
                c = label(float(row["latitude"]), float(row["longitude"]))
                out.setdefault(t, {}).setdefault(c, []).append(
                    [row["id"], float(row["mag"])]
                )
    return out


def group_indices(rows, delta):
    s = np.sign(delta["cart"] - delta["ridge"]).astype(int) + 1
    t = np.sign(delta["deep"] - delta["ridge"]).astype(int) + 1
    for feature, x in (
        ("ageH", np.expm1(rows["x"][:, 2].astype(float))),
        ("maxM", rows["x"][:, 3]),
        ("soon", rows["mu"]),
    ):
        cuts = CLOCK[feature]
        yield (
            feature,
            np.searchsorted(cuts, x, side="right"),
            [str(v) for v in [0] + cuts],
        )
    yield (
        "cartDeepVsRidge",
        s * 3 + t,
        [f"{a}-{b}" for a in DIRECTION for b in DIRECTION],
    )


def aggregate(y, mu, delta, first=None):
    if first is None:
        first = (y > 0).astype(float)
    diff = delta["cart"] - delta["deep"]
    expected = {k: mu * np.exp(delta[k]) for k in METHODS}
    term = expected["deep"] - expected["cart"]
    vals = dict(
        events=y,
        occupied=first,
        soon=mu,
        firstLog=first * diff,
        repeatLog=(y - first) * diff,
        penalty=term,
        cartMinusDeep=term + y * diff,
    )
    for k in METHODS:
        vals[k + "Expected"] = expected[k]
        vals[k + "VsSoon"] = y * delta[k] - (expected[k] - mu)
    return vals


def bins(vals, j, names):
    counts = np.bincount(j, minlength=len(names))
    sums = {k: np.bincount(j, weights=v, minlength=len(names)) for k, v in vals.items()}
    return {
        name: dict(
            cellIssues=int(counts[i]), **{k: float(v[i]) for k, v in sums.items()}
        )
        for i, name in enumerate(names)
    }


def total(vals, n):
    return dict(cellIssues=int(n), **{k: float(v.sum()) for k, v in vals.items()})


def combine(items):
    return {k: sum(item[k] for item in items) for k in items[0]}


def trace(row, m, delta, contribution):
    z = np.clip((row["x"].astype(float) - m["center"]) / m["sd"], -4, 4)

    def lin(beta):
        return beta[0] + sum(float(j) * w for j, w in zip(z, beta[1:], strict=True))

    a = float(np.clip(lin(m["beta"]), -0.8, 0.8))
    require(abs(0.75 * a - delta["ridge"]) < 1e-12, "Bad ridge")
    out = dict(
        date=iso(row["day"]),
        cell=int(row["cell"]),
        latLon=center(int(row["cell"])),
        events=int(row["y"]),
        soon=float(row["mu"]),
        ridge=float(row["mu"] * math.exp(0.75 * a)),
        contribution=float(contribution),
        x=dict(zip(ACTIVE, row["x"].tolist(), strict=True)),
    )
    for k, family in [(0, "cart"), (3, "deep")]:
        paths = []
        for p in m["extra"][k]:
            path = []
            if family == "cart":
                node = p["basis"]["Cart"][0]
                while "Fork" in node:
                    j, cut, left, right = node["Fork"]
                    path.append(
                        dict(
                            feature=ACTIVE[j],
                            z=float(z[j]),
                            cut=cut,
                            left=bool(z[j] <= cut),
                        )
                    )
                    node = left if z[j] <= cut else right
                term = p["alpha"][node["Leaf"]]
            else:
                vec = quantize(z).tolist()
                units = p["basis"]["Makoto"]["proposal"]["Chain"]["units"]
                term = 0.0
                for unit, w in zip(units, p["alpha"], strict=True):
                    raw = unit["bias"] + sum(vec[j] * coef for j, coef in unit["terms"])
                    inp = [
                        dict(
                            name=ACTIVE[j] if j < 16 else f"unit {j - 15}",
                            value=vec[j] / 512,
                            coef=coef,
                        )
                        for j, coef in unit["terms"]
                    ]
                    vec.append(max(0, raw))
                    activation = vec[-1] / 512
                    term += w * activation
                    path.append(
                        dict(
                            inputs=inp,
                            bias=unit["bias"] / 512,
                            activation=activation,
                            alpha=w,
                        )
                    )
            overlap = lin(p["remove"])
            paths.append(
                dict(
                    path=path,
                    weighted=term,
                    overlap=overlap,
                    remainder=float(np.clip(term - overlap, -0.35, 0.35)),
                )
            )
        v = 0.75 * float(np.clip(a + sum(p["remainder"] for p in paths) / 2, -0.8, 0.8))
        require(abs(v - delta[family]) < 1e-12, "Bad local trace")
        out[family] = dict(log=v, expected=float(row["mu"] * math.exp(v)), paths=paths)
    return out


def block(archive, truth):
    y = archive["start"]
    ledger = read(SHOWCASE / f"ledger-1-{y}.json")
    events = np.zeros(N)
    starts = np.zeros(N)
    for d in ledger:
        obs = truth.get(d["t"], {})
        require(
            sum(map(len, obs.values())) == d["n"] and len(obs) == d["occupied"],
            "Census mismatch",
        )
        for c, lst in obs.items():
            events[c] += len(lst)
            starts[c] += 1
    bg = table(y, "background")
    require(np.array_equal(bg["cell"], np.arange(N)), "Unexpected cell order")
    fit = RESULTS / f"models/1/{y}"
    fixed = changes(read(fit / "background.json"), bg)
    m = read(fit / "active.json")
    recent = table(y, "active")

    def group(r, v):
        return np.bincount(r["cell"], weights=v, minlength=N)

    all_mu = bg["mu"] + group(recent, recent["mu"])
    require(
        np.array_equal(events, bg["y"] + group(recent, recent["y"])), "Labels mismatch"
    )
    result = dict(start=y, issues=len(ledger), events=int(events.sum()))
    arrays = {}
    for mode in MODES:
        rows = recent if mode == "ordinary" else table(y, mode)
        val = changes(m, rows)
        mu = all_mu - group(rows, rows["mu"])
        outside_events = events - group(rows, rows["y"])
        occupied = starts - group(rows, rows["y"] > 0)
        require(
            np.all((outside_events >= occupied) & (occupied >= 0) & (mu >= -1e-9)),
            "Bad mask",
        )
        outside = total(
            aggregate(outside_events, mu, fixed, occupied), len(ledger) * N - len(rows)
        )
        terms = aggregate(rows["y"], rows["mu"], val)
        active = total(terms, len(rows))
        overall = combine([active, outside])
        require(
            overall["events"] == archive["events"]
            and active["events"] == archive[mode]["activeEvents"],
            "Population discrepancy",
        )
        for part, stats in [
            ("active", active),
            ("outside", outside),
            ("total", overall),
        ]:
            for k in METHODS:
                require(
                    abs(stats[k + "VsSoon"] - archive[mode]["natsVsSoon"][k][part])
                    < TOL,
                    "Old score mismatch",
                )
        groups = {}
        for feature, j, names in group_indices(rows, val):
            g = bins(terms, j, names)
            require(
                abs(
                    combine(list(g.values()))["cartMinusDeep"] - active["cartMinusDeep"]
                )
                < TOL,
                "Grouped score mismatch",
            )
            groups[feature] = g
        result[mode] = dict(
            active=active, outside=outside, total=overall, groups=groups
        )
        if y == 2026:
            arrays[mode] = (rows, val)
            if mode == "ordinary":
                scores = terms["cartMinusDeep"]
                result["traces"] = {
                    k: trace(
                        rows[i], m, {name: v[i] for name, v in val.items()}, scores[i]
                    )
                    for k, i in (("cart", scores.argmax()), ("deep", scores.argmin()))
                }
    if y == 2026:
        from world import census

        result["daily"] = census(ledger, truth, arrays, fixed, result)
    return result


def summarize(blocks):
    out = {}
    for mode in MODES:
        rows = [b[mode] for b in blocks]
        s = {
            k: combine([row[k] for row in rows]) for k in ["active", "outside", "total"]
        }
        s["groups"] = {
            feature: {
                name: combine([row["groups"][feature][name] for row in rows])
                for name in group
            }
            for feature, group in rows[0]["groups"].items()
        }
        t = s["total"]
        s["perEvent"] = t["cartMinusDeep"] / t["events"]
        out[mode] = s
    return out


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--record", action="store_true")
    args = parser.parse_args()
    verify()
    truth = labels()
    archive = read(RESULTS / "delays.json")
    sequence = archive["extension"]["blocks"] + archive["replay"]["blocks"]
    with ThreadPoolExecutor(max_workers=2) as pool:
        work = [pool.submit(block, a, truth) for a in sequence]
        blocks = []
        for f in work:
            b = f.result()
            print(
                b["start"],
                *[round(b[mode]["total"]["cartMinusDeep"], 9) for mode in MODES],
                flush=True,
            )
            blocks.append(b)
    ext = blocks.pop(0)
    daily = ext.pop("daily")
    traces = ext.pop("traces")
    combined = dict(
        plan=(HERE / "PLAN.sha256").read_text().split()[0],
        metric="CART minus Deep, total nats except perEvent",
        status="post hoc",
        replay=summarize(blocks),
        extension=summarize([ext]),
        blocks=blocks + [ext],
        traces=traces,
    )
    for phase in ("replay", "extension"):
        for mode in MODES:
            v = combined[phase][mode]["perEvent"]
            require(
                abs(v + archive[phase][mode]["deepMinus"]["cart"]["gain"]) < 1e-10,
                "Published score mismatch",
            )
            print(phase, mode, v)
    for name, v in (("comparison", combined), ("daily", daily)):
        p = HERE / (name + ".json")
        if args.record:
            with p.open("x") as f:
                f.write(json.dumps(v, allow_nan=False, indent=2) + "\n")
        elif read(p) != v:
            raise ValueError(f"Changed {name}")


if __name__ == "__main__":
    main()
