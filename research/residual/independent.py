"""Rebuild all 18 count-score contrasts from the saved forecasts.

Run python3.11 research/residual/independent.py dev, replay or extension.
The output is a reproducibility check of inference and scoring, conditional
on the original feature tables and training results. Requires NumPy >=1.26.
"""

import argparse
from datetime import date
from functools import cache
import json
import math
from pathlib import Path
import subprocess
import sys

import numpy as np

HERE = Path(__file__).resolve().parent
RESULTS = HERE / "results"
ROOT = HERE.parent.parent
CACHE = ROOT / ".cache/residual/v1"
SHOWCASE = ROOT / ".cache/showcase/v1"
PHASES = {
    "dev": range(2004, 2014, 2),
    "replay": range(2014, 2026, 2),
    "extension": [2026],
}
N = 130392
TOL = 1e-7  # total nats in a two-year block, before any normalization
ROW = np.dtype(
    [("day", "<u4"), ("cell", "<u4"), ("y", "<u4"), ("mu", "<f8"), ("x", "<f4", (16,))]
)


def require(condition, detail):
    if not condition:
        raise ValueError(detail)


def rings(bands):
    sizes = [
        round(2 * bands * math.sin(math.pi * (i + 0.5) / bands)) for i in range(bands)
    ]
    return np.asarray(sizes)


@cache
def regions():
    """Apply the coarse grid index to the fine grid centers."""
    coarse = rings(18)
    ends = np.cumsum(coarse)
    fine = rings(320)
    require(fine.sum() == N, "Unexpected fine grid")
    area = np.empty(N, dtype=np.int64)
    start = 0
    for width in fine.tolist():
        y = (start + 0.5 * width) / N
        band = np.searchsorted(ends, math.floor(int(ends[-1]) * y), side="right")
        w = coarse[band]
        # Keep the degrees-to-bin conversion for centers on a coarse meridian.
        lon = 360.0 * (np.arange(width) + 0.5) / width - 180.0
        k = ((lon + 180.0) % 360.0 * w / 360.0).astype(np.int64)
        area[start : start + width] = ends[band] - w + np.minimum(k, w - 1)
        start += width
    return area


def quantize(z):
    # Rust f64::round breaks ties away from zero, unlike np.rint.
    fraction, whole = np.modf(np.abs(z) * 512.0)
    return np.copysign(whole + (fraction >= 0.5), z).astype(np.int64)


def form(params, columns):
    value = params["bias"]
    for index, weight in params["terms"]:
        value = value + weight * columns[index]
    return value


def leaf_indices(node, columns):
    if "Leaf" in node:
        return node["Leaf"]["slot"]
    split = node["Split"]
    values = form(split["first"], columns)
    if split["second"] is not None:
        values = np.maximum(values, form(split["second"], columns))
    return np.where(
        values <= split["threshold"],
        leaf_indices(split["left"], columns),
        leaf_indices(split["right"], columns),
    )


def linear(w, z):
    require(len(w) == 17, "Need intercept followed by 16 slopes")
    return w[0] + np.einsum("ij,j->i", z, w[1:])


def cart(node, z):
    if "Leaf" in node:
        return node["Leaf"]
    j, cut, left, right = node["Fork"]
    return np.where(z[:, j] <= cut, cart(left, z), cart(right, z))


def nonlinear(fit, family, z, q):
    alpha = np.asarray(fit["alpha"])
    if family == "cart":
        tree, width = fit["basis"]["Cart"]
        require(len(alpha) == width, "Missing CART terms")
        return np.clip(alpha[cart(tree, z)] - linear(fit["remove"], z), -0.35, 0.35)
    basis = fit["basis"]["Makoto"]
    require(basis["family"].lower() == family, "Wrong proposal order")
    require(basis["input_scale"] == 512, "Unexpected proposal scale")
    require(len(alpha) == basis["width"], "Missing rate parameters")
    cols = list(q.T)
    proposal = basis["proposal"]
    if not len(alpha):
        raw = 0.0
    elif family in ("tree", "geometry"):
        raw = alpha[leaf_indices(proposal["Partition"], cols)]
    else:
        units = proposal["Chain"]["units"]
        require(len(units) == len(alpha), "Missing hidden activation")
        raw = 0.0
        for unit, w in zip(units, alpha, strict=True):
            activation = np.maximum(0, form(unit, cols))
            cols.append(activation)
            raw = raw + (w / 512) * activation
    return np.clip(raw - linear(fit["remove"], z), -0.35, 0.35)


def predict(fit, x):
    center, sd = [np.asarray(fit[k], dtype=np.float64) for k in ("center", "sd")]
    require(np.all(sd > 0), "Invalid standardization")
    z = np.clip((x - center) / sd, -4.0, 4.0)
    q = quantize(z)
    anchor = np.clip(linear(fit["beta"], z), -0.8, 0.8)
    out = {"ridge": 0.75 * anchor}
    for index, family in enumerate(("cart", "tree", "geometry", "deep")):
        a, b = [nonlinear(term, family, z, q) for term in fit["extra"][index]]
        out[family] = 0.75 * np.clip(anchor + (a + b) / 2.0, -0.8, 0.8)
        if family in ("geometry", "deep"):
            out[family + "-a"] = 0.75 * np.clip(anchor + a, -0.8, 0.8)
            out[family + "-b"] = 0.75 * np.clip(anchor + b, -0.8, 0.8)
    return out


def conserve(mu, change, group):
    before = np.bincount(group, weights=mu)
    proposed = np.bincount(group, weights=mu * np.exp(change))
    local = change + np.log(before[group] / proposed[group])
    final = np.bincount(group, weights=mu * np.exp(local))
    require(np.allclose(final, before, atol=1e-13, rtol=1e-12), "Conservation failed")
    return local


def score(rows, change):
    value = rows["y"] * change - rows["mu"] * np.expm1(change)
    return float(np.sum(value, dtype=np.float64))


def daynum(y, m=1, d=1):
    return (date(y, m, d) - date(1970, 1, 1)).days


@cache
def moments(part, h, year):
    # Read only the training block. Cache its sufficient statistics, not its rows.
    rows = np.memmap(CACHE / f"{part}-{h}-{year}.bin", dtype=ROW, mode="r")
    require(rows["day"].min() >= daynum(year), "Early training issue")
    require(int(rows["day"].max()) + h <= daynum(year + 2), "Overlapping labels")
    mu, x = rows["mu"], rows["x"]
    return (
        len(rows),
        int(rows["y"].sum()),
        float(mu.sum()),
        np.einsum("i,ij->j", mu, x, dtype=np.float64),
        np.einsum("i,ij,ij->j", mu, x, x, dtype=np.float64),
    )


def training(fit, part, h, year):
    past = [moments(part, h, t) for t in range(2000, year, 2)]
    size, events, expected, first, second = [sum(v) for v in zip(*past, strict=True)]
    require((size, events) == (fit["rows"], fit["events"]), "Wrong training population")
    require(abs(expected - fit["expected"]) < TOL, "Training exposure")
    center = first / expected
    sd = np.sqrt(np.maximum(1e-12, second / expected - center**2))
    error = float(
        max(np.max(np.abs(center - fit["center"])), np.max(np.abs(sd - fit["sd"])))
    )
    require(error < 1e-7, f"Training moments differ by {error}")
    return error


def block(h, year):
    require(h in (1, 7, 30) and year in range(2004, 2027, 2), "Outside the replay")
    start = daynum(year)
    end = min(daynum(year + 2), daynum(2026, 12, 22))
    schedule = np.arange(start, end - h + 1, h)
    ledger = json.loads((SHOWCASE / f"ledger-{h}-{year}.json").read_text())
    require(np.array_equal([d["t"] for d in ledger], schedule), "Wrong issue times")
    due = math.fsum(d["due"][1] * d["level"][1] for d in ledger)
    expected, events, parts = 0.0, 0, {}
    sizes, moment_errors = {}, {}
    for part in ("background", "active"):
        path = CACHE / f"{part}-{h}-{year}.bin"
        require(path.stat().st_size % ROW.itemsize == 0, f"Partial row in {path}")
        rows = np.fromfile(path, dtype=ROW)
        day, cell = rows["day"], rows["cell"]
        require(np.max(cell) < N and np.isfinite(rows["x"]).all(), "Invalid cell")
        active = part == "active"
        require(
            np.all(rows["mu"] > 0 if active else rows["mu"] >= 0), "Invalid exposure"
        )
        require(np.all(rows["y"][rows["mu"] == 0] == 0), "Event outside exposure")
        if active:
            days, counts = np.unique(day, return_counts=True)
            keys = day.astype(np.int64) * N + cell
            require(
                np.all(keys[1:] > keys[:-1]), "Repeated or out-of-order active cell"
            )
            require(
                dict(zip(days, counts, strict=True))
                == {d["t"]: d["modeled"] for d in ledger if d["modeled"]},
                "Incorrect active exposure",
            )
            groups = regions()[cell] + (day.astype(np.int64) - start) // h * int(
                rings(18).sum()
            )
        else:
            require(
                np.array_equal(cell, np.arange(N)) and (day == start).all(),
                "Wrong background",
            )
        expected += float(rows["mu"].sum())
        events += int(rows["y"].sum())
        sizes[part] = len(rows)
        model = RESULTS / f"models/{h}/{year}/{part}.json"
        fit = json.loads(model.read_text())
        moment_errors[part] = training(fit, part, h, year)
        changes = predict(fit, rows["x"])
        sums = {}
        for name, change in changes.items():
            sums[name] = score(rows, change)
            sums[name + "-local"] = (
                score(rows, conserve(rows["mu"], change, groups))
                if active
                else sums[name]
            )
        parts[part] = sums

    require(events == sum(d["n"] for d in ledger), "Events disagree with the ledger")
    require(abs(expected - due) < TOL, "Soon exposure differs from the ledger")
    gains = {
        name: parts["active"][name] + parts["background"][name]
        for name in parts["active"]
    }
    rust = json.loads((RESULTS / f"gains-{h}-{year}.json").read_text())
    require((rust["days"], rust["start"]) == (h, year), "Incorrect score window")
    require(events == rust["events"], "Scorers use different event totals")
    all_gains = dict(gains)
    for part, values in parts.items():
        all_gains.update({f"{part}-{k}": v for k, v in values.items()})
    require(all_gains.keys() == rust["gains"].keys(), "Expected all methods")
    errors = {name: abs(num - rust["gains"][name]) for name, num in all_gains.items()}
    for name, error in errors.items():
        require(error < TOL, f"{h} days {year} {name}: disagreement of {error} nats")
    return {
        "days": h,
        "year": year,
        "issues": len(schedule),
        "events": events,
        "records": sizes,
        "maxMomentErrors": moment_errors,
        "soonExpected": expected,
        "parts": parts,
        "gains": gains,
        "absoluteErrors": errors,
    }


def run(phase):
    if phase != "dev":
        subprocess.run(
            ["python3", "research/residual/study.py", "check"], check=True, cwd=ROOT
        )
    results = [block(h, y) for y in PHASES[phase] for h in (1, 7, 30)]
    return {
        "phase": phase,
        "units": "total nats relative to Soon",
        "absoluteTolerance": TOL,
        "maxError": max(max(row["absoluteErrors"].values()) for row in results),
        "blocks": results,
    }


def compare(fresh, stored, path="record"):
    """Check the archived report, allowing for numerical library differences."""
    if isinstance(fresh, dict):
        require(fresh.keys() == stored.keys(), path)
        for key, value in fresh.items():
            compare(value, stored[key], f"{path}/{key}")
    elif isinstance(fresh, list):
        for i, (value, saved) in enumerate(zip(fresh, stored, strict=True)):
            compare(value, saved, f"{path}/{i}")
    elif isinstance(fresh, float):
        require(abs(fresh - stored) < TOL, path)
        if "Error" in path:
            require(0 <= stored < TOL, path)
    else:
        require(fresh == stored, path)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("phase", choices=PHASES)
    parser.add_argument(
        "--check", action="store_true", help="require an existing record"
    )
    args = parser.parse_args()
    summary = run(args.phase)
    output = RESULTS / f"independent-{args.phase}.json"
    if args.check or output.is_file():
        stored = json.loads(output.read_text())
        compare(summary, stored)
    else:
        with output.open("x") as f:
            json.dump(summary, f, indent=2, allow_nan=False)
            f.write("\n")
    print(
        f"{args.phase}: verified {len(summary['blocks']) * 18} block gains and both parts of each, largest difference {summary['maxError']:.3g} nats"
    )


if __name__ == "__main__":
    if sys.version_info < (3, 11):
        sys.exit("Python 3.11+ required")
    main()
