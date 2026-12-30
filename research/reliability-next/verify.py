"""Independent count-score audit of the exported bivariate bases and coefficients."""

import argparse
from concurrent.futures import ProcessPoolExecutor
from datetime import date
import json
import math
import os
from pathlib import Path
import subprocess
import sys

# Limit numerical libraries in both workers before importing NumPy.
os.environ["VECLIB_MAXIMUM_THREADS"] = "1"
os.environ["OPENBLAS_NUM_THREADS"] = "1"
os.environ["OMP_NUM_THREADS"] = "1"
os.environ["MKL_NUM_THREADS"] = "1"

import numpy as np
import archive as data

HERE = Path(__file__).resolve().parent
RESULTS = HERE / "results"
PROGRAMS = ("cart", "relu", "deep", "geometry")
METHODS = ("ridge", *PROGRAMS, "mixed")
MODES = ("revised", "delayed")
PERIODS = {
    "dev": range(2004, 2014, 2),
    "replay": range(2014, 2026, 2),
    "extension": [2026],
}
N = 130392
TOL = 1e-7


def require(ok, detail):
    if not ok:
        raise ValueError(detail)


def safe(year, horizon):
    require(horizon in (1, 7, 30) and year in range(2000, 2027, 2), "Outside study")
    require(
        year < 2014 or (RESULTS / "choice.json").is_file(), "Missing development lock"
    )


def day(year, month=1, d=1):
    return (date(year, month, d) - date(1970, 1, 1)).days


def schedule(year, horizon):
    safe(year, horizon)
    stop = min(day(year + 2), day(2026, 12, 22))
    return range(day(year), stop - horizon + 1, horizon)


def cells(rows):
    return np.bincount(rows["cell"], weights=rows["mu"], minlength=N), np.bincount(
        rows["cell"], weights=rows["n" if "n" in rows.dtype.names else "y"], minlength=N
    )


def check_data(year, h, s, dynamic, fixed, background, days):
    """Check disjoint forecast coverage against prior-study counts and exposures."""
    safe(year, h)
    start = day(year)
    require(list(schedule(year, h)) == [d["t"] for d in days], "Issue schedule")
    require(
        np.array_equal(background["cell"], np.arange(N))
        and np.all(background["day"] == start),
        "Spatial indexing",
    )
    require(
        fixed.shape == (N, 2) and np.isfinite(fixed).all() and fixed.min() >= 0,
        "Fixed cells",
    )
    require(np.all(dynamic["cell"] < N) and np.all(dynamic["mu"] > 0), "Dynamic cells")
    ids = dynamic["day"].astype(np.int64) * N + dynamic["cell"]
    require(np.all(np.diff(ids) > 0), "Dynamic ordering")
    ix = dynamic["day"].astype(np.int64) - start
    require(
        np.all((ix >= 0) & (ix % h == 0) & (ix // h < len(days))), "Off-schedule cell"
    )
    seen = data.table("delayed" if s else "active", h, year)
    flags = dynamic["z"][:, 24:27]
    present = flags[:, 0] == 32
    require(
        np.all((flags[:, 0] == 0) | present)
        and np.all(flags[:, 1] == s * 32)
        and np.all(flags[:, 2] == s * flags[:, 0]),
        "Reporting indicators",
    )
    require(
        np.array_equal(dynamic["day"][present], seen["day"])
        and np.array_equal(dynamic["cell"][present], seen["cell"]),
        "Reported subset",
    )
    require(
        np.array_equal(dynamic["n"][present], seen["y"])
        and np.allclose(dynamic["mu"][present], seen["mu"], rtol=0, atol=1e-10),
        "Reported counts or rates",
    )
    require(np.all(dynamic["mu"][~present] >= h * 0.001), "Below-threshold cells")
    # The prior-study fixed table excluded the revised activity gate only.
    old_mu, old_y = cells(seen if not s else data.table("active", h, year))
    mu, y = cells(dynamic)
    y += fixed[:, 1]
    mu += fixed[:, 0]
    require(np.array_equal(y, old_y + background["y"]), "Lost labels")
    require(np.max(np.abs(mu - (old_mu + background["mu"]))) < 1e-8, "Lost exposure")
    require(int(y.sum()) == sum(d["n"] for d in days), "Ledger count")
    require(
        abs(float(mu.sum()) - math.fsum(d["level"][1] * d["due"][1] for d in days))
        < TOL,
        "Ledger exposure",
    )


def standardize(x, model):
    """Use signed integers in units of 1/32, preserving both endpoints."""
    x = np.asarray(x, dtype=np.float64)
    center, sd = (np.asarray(model[k], dtype=np.float64) for k in ("center", "sd"))
    require(x.shape[1:] == center.shape == sd.shape and np.all(sd > 0), "Invalid scale")
    z = np.rint(32 * (x - center) / sd)
    require(np.isfinite(z).all(), "Non-finite predictor")
    return np.clip(z, -128, 128).astype(np.int32)


def integer(v):
    x = 512 * v
    require(math.isfinite(x) and x == int(x), "Non-dyadic split or bias")
    return int(x)


def affine(form, columns):
    # Makoto coefficients are integers. Signed activations use units of 1/512.
    value = integer(form["b"])
    for w, x in zip(form["w"], columns, strict=True):
        require(isinstance(w, int), "Noninteger direction")
        if w:
            value = value + w * x
    return value


def leaves(node, columns, alpha):
    if isinstance(node, int):
        require(0 <= node < len(alpha), "Leaf slot missing")
        return alpha[node]
    projection = affine(node["a"], columns)
    if node["b"] is not None:
        projection = np.maximum(projection, affine(node["b"], columns))
    return np.where(
        2 * projection <= integer(2 * node["cut"]),
        leaves(node["left"], columns, alpha),
        leaves(node["right"], columns, alpha),
    )


def component(rule, x, y):
    """Read just the stored forms and refit coefficients, bypassing training code."""
    basis = rule["basis"]
    alpha = rule["alpha"]
    cols = [16 * x, 16 * y]
    raw = 0.0
    if "units" in basis:
        for form, w in zip(basis["units"], alpha, strict=True):
            cols.append(np.maximum(affine(form, cols), 0))
            raw = raw + cols[-1] * (w / 512)
    elif basis["tree"] is not None:
        raw = leaves(basis["tree"], cols, alpha)
    else:
        require(not len(alpha), "Unexpected coefficient with empty basis")
    a, b, c = rule["subtract"]
    return np.clip(raw - (a + x * (b / 32) + y * (c / 32)), -0.3, 0.3)


def predict(model, x):
    """Evaluate every input directly. No lattice slots or precomputed responses."""
    z = standardize(x, model)
    beta = np.asarray(model["beta"], dtype=float)
    require(len(beta) == z.shape[1] + 1, "Missing slopes")
    anchor = np.clip(beta[0] + np.einsum("ij,j->i", z, beta[1:]) / 32, -0.8, 0.8)
    output = {k: np.zeros(len(z)) for k in PROGRAMS}
    columns = np.ascontiguousarray(z.T)
    for pair in model["pairs"]:
        i, j = pair["axes"]
        require(set(pair["rules"]) == set(PROGRAMS), "Missing family")
        for k in PROGRAMS:
            output[k] += component(pair["rules"][k], columns[i], columns[j])
    output["mixed"] = (
        4 * output["deep"] + 3 * output["relu"] + 3 * output["geometry"]
    ) / 10
    output["ridge"] = np.zeros(len(z))
    return {
        k: 0.8 * np.clip(anchor + 0.55 * np.clip(output[k], -0.55, 0.55), -0.8, 0.8)
        for k in METHODS
    }


def score(y, mu, change):
    require(np.all(np.abs(change) <= 0.640000000001), "Log change outside bounds")
    return float(np.sum(y * change + mu - mu * np.exp(change), dtype=float))


def population(a, b, background):
    yield "dynamic", a["z"], a["mu"], a["n"]
    yield "fixed", background["x"], b[:, 0], b[:, 1]


def refit_check(model, part, h, y, stats):
    require(
        (model["part"], model["horizon"], model["year"], model["lastBlock"])
        == (part, h, y, y - 2),
        "Model from wrong block",
    )
    require(
        model["rows"] == stats["rows"] and model["observed"] == stats["obs"],
        "Training population mismatch",
    )
    require(abs(model["expected"] - stats["mu"]) < TOL, "Training exposure mismatch")
    center = stats["one"] / stats["mu"]
    sd = np.sqrt(np.maximum(1e-10, stats["two"] / stats["mu"] - center * center))
    err = float(
        max(np.max(abs(center - model["center"])), np.max(abs(sd - model["sd"])))
    )
    require(err < TOL, f"Training moments mismatch {err}")
    return err


def block(h, y, history, evaluate):
    safe(y, h)
    days = data.ledger(h, y)
    b = data.table("background", h, y)
    models, report = {}, {}
    if evaluate:
        moment_errors = {}
        for key in ("dynamic", "fixed"):
            m = json.loads((RESULTS / f"models/{h}-{y}-{key}.json").read_bytes())
            moment_errors[key] = refit_check(m, key, h, y, history[key])
            models[key] = m
        reference = json.loads((RESULTS / f"gains/{h}-{y}.json").read_bytes())
    for s, mode in enumerate(MODES):
        dynamic, fixed = data.dynamic(h, y, s), data.fixed(h, y, s)
        check_data(y, h, s, dynamic, fixed, b, days)
        parts = {}
        for part, inputs, mu, n in population(dynamic, fixed, b):
            # Every scenario supplies half the exposure and half the events.
            # Identical fixed predictors are stored only once in the fitter.
            stats = history[part]
            if part == "dynamic" or s == 0:
                stats["rows"] += len(inputs)
            stats["obs"] += float(n.sum()) / 2
            stats["mu"] += float(mu.sum()) / 2
            gains = {k: [] for k in METHODS}
            for i in range(0, len(inputs), 65536):
                chunk = slice(i, i + 65536)
                x = inputs[chunk].astype(float)
                if part == "dynamic":
                    x /= 32
                weight = mu[chunk] * 0.5
                stats["one"] += np.einsum("i,ij->j", weight, x)
                stats["two"] += np.einsum("i,ij,ij->j", weight, x, x)
                if evaluate:
                    for k, d in predict(models[part], x).items():
                        gains[k].append(score(n[chunk], mu[chunk], d))
            if evaluate:
                parts[part] = {k: math.fsum(v) for k, v in gains.items()}
        if evaluate:
            old = reference[mode]
            errors = []
            total = {}
            for k in METHODS:
                total[k] = sum(p[k] for p in parts.values())
                errors.extend(abs(p[k] - old[key][k]) for key, p in parts.items())
                errors.append(abs(total[k] - sum(old[key][k] for key in parts)))
            require(
                all(e < TOL for e in errors),
                f"{mode}/{h}/{y} score mismatch {max(errors)}",
            )
            report[mode] = {
                "dynamicRows": len(dynamic),
                "gain": total,
                "parts": parts,
                "maxError": max(errors),
            }
    if evaluate:
        return {
            "days": h,
            "year": y,
            "events": sum(d["n"] for d in days),
            "issues": len(days),
            "maxMomentError": max(moment_errors.values()),
            **report,
        }


def horizon(args):
    phase, h = args
    years = PERIODS[phase]
    history = {
        k: {"rows": 0, "mu": 0.0, "obs": 0.0, "one": 0.0, "two": 0.0}
        for k in ("dynamic", "fixed")
    }
    rows = []
    for year in range(2000, max(years) + 1, 2):
        result = block(h, year, history, year in years)
        if result:
            rows.append(result)
            print("verified", h, year, flush=True)
    return rows


def compare(a, b):
    if isinstance(a, dict):
        require(a.keys() == b.keys(), "Changed schema")
        for key, value in a.items():
            compare(value, b[key])
    elif isinstance(a, list):
        for u, v in zip(a, b, strict=True):
            compare(u, v)
    elif isinstance(a, float):
        require(abs(a - b) < TOL, "Archived values differ")
    else:
        require(a == b, "Archived values differ")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("phase", choices=PERIODS)
    parser.add_argument(
        "--check", action="store_true", help="Require a saved audit record"
    )
    args = parser.parse_args()
    if args.phase != "dev":
        safe(PERIODS[args.phase][0], 1)
        subprocess.run(
            [sys.executable, "-B", HERE / "study.py", "check"],
            check=True,
            cwd=HERE.parents[1],
        )
    with ProcessPoolExecutor(max_workers=2) as pool:
        groups = list(pool.map(horizon, [(args.phase, h) for h in (1, 7, 30)]))
    blocks = [b for g in groups for b in g]
    max_error = max(b[s]["maxError"] for b in blocks for s in MODES)
    report = {
        "phase": args.phase,
        "units": "total nats versus Soon",
        "tolerance": TOL,
        "blocks": blocks,
        "maxError": max_error,
    }
    path = RESULTS / f"verification-{args.phase}.json"
    if args.check or path.exists():
        compare(report, json.loads(path.read_bytes()))
    else:
        with path.open("x") as out:
            json.dump(report, out, allow_nan=False, indent=2)
            out.write("\n")
    print(
        f"{args.phase} verified {len(blocks) * len(MODES) * len(METHODS)} gains and both parts, max error {max_error:.3g} total nats"
    )


if __name__ == "__main__":
    main()
