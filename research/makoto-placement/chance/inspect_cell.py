"""Inspect one archived weekly conversion with supplied M5+ model inputs."""

import argparse
import math
import json
from pathlib import Path

HERE = Path(__file__).resolve().parent


def clip(x, b):
    return min(b, max(-b, x))


def dot(x, y):
    return math.fsum(a * b for a, b in zip(x, y, strict=True))


def form(unit, features):
    return unit["b"] + dot(unit["w"], features)


def leaves(node):
    if isinstance(node, int):
        return 1
    return leaves(node["left"]) + leaves(node["right"])


def tree(node, features):
    if node is None:
        return []
    n = leaves(node)
    while not isinstance(node, int):
        u = form(node["a"], features)
        if node["b"] is not None:
            u = max(u, form(node["b"], features))
        node = node["left" if u <= node["cut"] else "right"]
    return [int(i == node) for i in range(n)]


def terms(record, x, kind):
    entries = []
    for axes, rule in zip(record["groups"], record["rules"], strict=True):
        values = [x[k] for k in axes]
        for name in ("cart",) if kind == "cart" else ("relu", "deep", "geometry"):
            block = rule[name]
            if "tree" in block:
                entries.extend(tree(block["tree"], values))
            else:
                v = values.copy()
                for unit in block["units"]:
                    val = max(0, form(unit, v))
                    entries.append(val)
                    v.append(val)
    return entries


def model(year, kind):
    if year not in range(2014, 2027, 2):
        raise ValueError("Use a historical fitting block")
    r = json.loads((HERE / f"fits/{year}-{kind}.json").read_bytes())
    if (r["kind"], r["year"], r["through"]) != (kind, year, year - 1):
        raise ValueError("Model mismatch")
    return r


def inspect(
    r,
    two_probability,
    two_mean,
    binary_probability,
    activity_mean,
    sequence_mean,
    soon_mean,
    daily_steady,
):
    if any(
        not math.isfinite(v) or v <= 0
        for v in (
            two_probability,
            two_mean,
            binary_probability,
            activity_mean,
            sequence_mean,
            soon_mean,
            daily_steady,
        )
    ):
        raise ValueError("Expected positive finite probabilities and rates")
    if two_probability >= 1 or binary_probability >= 1 or two_probability > two_mean:
        raise ValueError("Inconsistent source forecasts")
    mu = sequence_mean if r["kind"] == "sequence" else activity_mean
    a, b = two_probability, binary_probability
    prior = a + 0.65 * (b - a) / (1 + 10 * a)
    base = min(mu, -math.expm1(math.log1p(-prior) * math.sqrt(mu / two_mean)))
    if not 0 < base < 1:
        raise ValueError("Outside numerical range")
    v = [
        math.log2(a),
        math.log2(soon_mean / (daily_steady * 7)),
        8 * math.log(mu / two_mean),
        30 * math.log(mu / activity_mean),
        10 * math.log(a / -math.expm1(-two_mean)),
        12 * math.log(b / a),
    ]
    bounds = [(-23, 0), (-2, 5), (-2, 2), (-2, 2), (-3, 1), (-2, 2)]
    bins = [max(lo, min(hi, round(y))) for y, (lo, hi) in zip(v, bounds, strict=True)]
    x = [
        clip(round(32 * (y - center) / sd) / 32, 4)
        for y, center, sd in zip(bins, r["center"], r["sd"], strict=True)
    ]
    linear = dot([1, *x], r["beta"])
    result = dict(
        year=r["year"],
        source=r["kind"],
        upperBound=min(1, mu),
        blended=prior,
        start=base,
        bins=bins,
        standardized=x,
        linear=linear,
    )
    for name in ["ridge", "cart", "makoto"]:
        if name == "cart" and name not in r:
            continue
        nonlinear = 0
        if name != "ridge":
            w = r[name]
            nonlinear = dot(terms(r, x, name), w["alpha"]) - dot([1, *x], w["remove"])
        eta = 0.6 * clip(linear + clip(nonlinear, 0.15), 0.30)
        p = base * math.exp(eta) / (1 + base * math.expm1(eta))
        result[name] = dict(
            projected=nonlinear,
            logOddsChangeBeforeCeiling=eta,
            ceilingApplied=p > mu,
            chance=min(p, mu),
        )
    return result


if __name__ == "__main__":
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument(
        "--year",
        required=True,
        type=int,
        choices=range(2014, 2027, 2),
        help="First year of the two-year model block",
    )
    p.add_argument(
        "--activity-only",
        action="store_true",
        help="Apply the separately fitted activity-only control",
    )
    for name in (
        "two-probability",
        "two-mean",
        "binary-probability",
        "activity-mean",
        "sequence-mean",
        "soon-mean",
        "daily-steady",
    ):
        p.add_argument("--" + name, type=float, required=True)
    args = vars(p.parse_args())
    record = model(
        args.pop("year"), "activity" if args.pop("activity_only") else "sequence"
    )
    try:
        print(json.dumps(inspect(record, **args), indent=2, allow_nan=False))
    except ValueError as e:
        p.error(str(e))
