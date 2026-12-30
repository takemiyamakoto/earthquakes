"""Independent per-origin allocation, lattice evaluation and explicit normalization."""

from collections import defaultdict
from math import fsum, log1p, log
import numpy as np
from geometry_check import require, error

MODELS = ("ridge", "cart", "makoto", "isotropic", "noSmall", "rotated")


def allocations(z, minor, t, h, steady, full):
    """Loop over all links once. Resolve exact ties by source before grouping."""
    loads = defaultdict(float)
    winners = {}
    support = defaultdict(float)
    for when, cell, _, weight in minor:
        support[int(cell)] += weight * log1p(h / (t - when + 0.04))
    for row in z:
        when, cell, owner, magnitude, radius = row[:5]
        cell = int(cell)
        size = magnitude - 5
        width = 23 + min(70.0, 6 * 10 ** (0.45 * size))
        # Equivalent radial factor, avoiding the main power expression.
        rate = (
            10 ** (0.75 * size)
            * log1p(h / (t - when + 0.03))
            * width
            / (width * width + radius * radius) ** 1.5
        )
        loads[cell] += rate
        key = (rate, -owner)
        if cell not in winners or key > winners[cell][0]:
            winners[cell] = key, width, row
    groups = defaultdict(list)
    for cell in sorted(winners):
        groups[-int(winners[cell][0][1])].append(cell)

    keys, features, owners = [], [], []
    for origin in sorted(groups):
        group = groups[origin]
        typical = fsum(steady[i] for i in group) / len(group)
        avg = fsum(full["sequence"][i] for i in group) / len(group)
        for i in group:
            (rate, _), width, row = winners[i]
            when, _, _, mag, radius, home, axis, n = row
            m = full["sequence"][i]
            values = [
                {1: -1.5, 7: 0.0, 30: 1.5}[h],
                mag - 5.0,
                log1p(12 * (t - when)) - 2.7,
                radius / 45 - 1.5,
                home,
                2 * log1p(radius / width) - 1.5,
                0.55 * log(steady[i] / typical),
                0.65 * log(m / (steady[i] * h)),
                log(loads[i] / rate),
                log1p(4 * loads[i] / m),
                axis * 3,
                log1p(support[i]),
                0.65 * log(m / avg),
                log1p(n) - 1.5,
            ]
            features.append([min(32, max(-32, round(8 * float(x)))) for x in values])
            keys.append(i)
            owners.append(origin)
    return (
        np.array(keys, int),
        np.array(owners, int),
        np.asarray(features, int).reshape(-1, 14),
    )


def affine(unit, raw):
    weights = np.asarray(unit["w"])
    require(weights.dtype.kind == "i", "noninteger weights")
    bias = unit["b"] * 512
    require(bias == int(bias), "off lattice")
    return weights @ raw + int(bias)


def route(node, raw, leaves):
    if type(node) is int:
        require(node == len(leaves), "leaf numbering")
        leaves.append(node)
        return node
    a = affine(node["a"], raw)
    if node["b"] is not None:
        a = np.maximum(a, affine(node["b"], raw))
    threshold = node["cut"] * 1024
    require(threshold == int(threshold), "half-unit split")
    left = route(node["left"], raw, leaves)
    right = route(node["right"], raw, leaves)
    return np.where(a * 2 <= int(threshold), left, right)


def nonlinear(x, fit, kind):
    if kind == "ridge":
        return np.zeros(len(x))
    rec = fit[kind]
    out = -(np.array(rec["remove"]) @ x.T) / 8
    weights = iter(rec["alpha"])
    for cols, group in zip(fit["axes"], fit["rules"], strict=True):
        inputs = x[:, cols].T.astype(np.int64) * 64
        for family in ("cart",) if kind == "cart" else ("relu", "deep", "geometry"):
            section = group[family]
            if "units" in section:
                state = inputs
                for unit in section["units"]:
                    act = np.maximum(0, affine(unit, state))
                    out += act * (next(weights) / 512)
                    state = np.vstack((state, act))
            elif section["tree"] is not None:
                leaves = []
                slot = route(section["tree"], inputs, leaves)
                out += np.array([next(weights) for _ in leaves])[slot]
    require(next(weights, None) is None, "unconsumed coefficients")
    return out


def offsets(features, model):
    results = []
    for name in MODELS:
        omit = {"isotropic": 10, "noSmall": 11}.get(name)
        fit = model[name if omit is not None else "full"]
        require(fit["omit"] == omit, "ablation")
        q = features.copy()
        if omit is not None:
            q[:, omit] = 0
            require(all(omit not in g for g in fit["axes"]), "unremoved axes")
        if name == "rotated":
            q[:, 10] *= -1
        kind = name if name in ("cart", "ridge") else "makoto"
        linear = np.array(fit["beta"]) @ q.T / 8
        term = nonlinear(q, fit, kind)
        results.append(
            np.clip(
                0.8 * linear.clip(-0.7, 0.7) + 0.55 * term.clip(-0.5, 0.5), -0.72, 0.72
            )
        )
    return np.column_stack(results)


def normalized(owner, m, delta):
    """Express each forecast as the original group mean total times a softmax."""
    result = np.empty_like(delta)
    ids = defaultdict(list)
    for j, k in enumerate(owner):
        ids[k].append(j)
    peak = 0.0
    for positions in ids.values():
        idx = np.array(positions)
        total = fsum(m[idx])
        eta = np.log(m[idx, None]) + delta[idx]
        numer = np.exp(eta - eta.max(0))
        result[idx] = total * numer / numer.sum(0)
        peak = max(
            peak, error(result[idx].sum(0), np.full(delta.shape[1], total), 1e-9)
        )
    require(np.isfinite(result).all() and (result > 0).all(), "rates")
    return result, peak


def forecast(model, rows, links, t, h, steady, full, learner):
    cells, owner, x = allocations(*links, t, h, steady, full)
    require(len(cells) > 0 and len(np.unique(cells)) == len(cells), "ownership")
    for field, out in (
        ("cell", cells),
        ("group", owner),
        ("x", x),
        ("mean", full["sequence"][cells]),
    ):
        np.testing.assert_array_equal(rows[field], out)
    hazard = -np.log1p(-full["p"].clip(max=1 - 1e-15)) / full["two"]
    err = error(hazard[cells], rows["hazard"])
    expected = full["sequence"]
    target = learner.predict(model, rows)
    with_fake = rows.copy()
    with_fake["n"] = (np.arange(len(rows)) % 29) + 2
    np.testing.assert_array_equal(target, learner.predict(model, with_fake))
    predicted, peak = normalized(owner, expected[cells], offsets(x, model))
    difference = error(predicted, target, 1e-9)
    detail = dict(
        groups=len(np.unique(owner)),
        assigned=len(cells),
        factors=err,
        groupError=peak,
        rateError=difference,
    )
    return cells, predicted, target, hazard, detail
