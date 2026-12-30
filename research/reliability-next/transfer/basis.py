"""Daily transfer inputs and the matched constrained estimators."""

import sys
import os
from pathlib import Path

# Set single-threaded BLAS before importing numerical libraries.
# ruff: noqa: E402
for key in (
    "OPENBLAS_NUM_THREADS",
    "VECLIB_MAXIMUM_THREADS",
    "OMP_NUM_THREADS",
    "MKL_NUM_THREADS",
):
    os.environ[key] = "1"
sys.dont_write_bytecode = True
HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent))
import numpy as np
import archive as data
import model as parent

sys.path.pop(0)

SCENARIOS = data.SCENARIOS
PARTS = ("dynamic", "fixed")
CONTROL = ("Soon", "ridge", "cart", "originalRidge", "originalCart", "linear", "tree")
TRIALS = (
    "transfer",
    "linear",
    "tree",
    "chainsOnly",
    "oldTreeOnly",
    "pairsOnly",
    "pairTreeOnly",
)
NAMES = (
    *TRIALS,
    "Soon",
    "ridge",
    "cart",
    "mixed",
    "originalRidge",
    "originalCart",
    "originalDeep",
)
TOL = 1e-7


def require(test, msg):
    if not test:
        raise ValueError(msg)


def old_effect(m, x):
    old = data.previous
    z = np.clip((x - np.asarray(m["center"])) / np.asarray(m["sd"]), -4, 4)
    q = old.quantize(z)
    a = old.linear(m["beta"], z).clip(-0.8, 0.8)
    out = [0.75 * a]
    for k, method in ((3, "deep"), (0, "cart")):
        u, v = [old.nonlinear(rule, method, z, q) for rule in m["extra"][k]]
        out.append(0.75 * np.clip(a + (u + v) * 0.5, -0.8, 0.8))
    return np.asarray(out).T


def pair_fields(m, x):
    z = parent.standardized(x, m)
    a = 0.8 * (parent.design(z) @ m["beta"]).clip(-0.8, 0.8)
    mix = []
    cart = []
    for term in m["pairs"]:
        i, j = term["axes"]
        index = (z[:, i].astype(np.int32) + 128) * 257 + z[:, j] + 128
        occupied = np.flatnonzero(np.bincount(index))
        left = (occupied // 257 - 128) / 32
        right = (occupied % 257 - 128) / 32
        response = {
            k: parent.response(rule, left, right) for k, rule in term["rules"].items()
        }
        for field, values in (
            (
                mix,
                0.4 * response["deep"]
                + 0.3 * response["relu"]
                + 0.3 * response["geometry"],
            ),
            (cart, response["cart"]),
        ):
            lookup = np.empty(257 * 257)
            lookup[occupied] = 0.8 * values
            field.append(lookup[index])
    return a, np.column_stack(mix), np.column_stack(cart)


def predictor_parts(anchor, old, mix, cart):
    require(mix.shape == cart.shape, "Incompatible rule counts")
    X = np.column_stack(
        [old[:, 0] - anchor, old[:, 1] - old[:, 0], old[:, 2] - old[:, 0], mix, cart]
    )

    def uniform(v):
        return np.clip(anchor + 0.55 * np.clip(v.sum(axis=1), -0.44, 0.44), -0.64, 0.64)

    refs = dict(
        Soon=np.zeros(len(anchor)),
        ridge=anchor,
        cart=uniform(cart),
        mixed=uniform(mix),
        originalRidge=old[:, 0],
        originalCart=old[:, 2],
        originalDeep=old[:, 1],
    )
    return X, refs


def columns(size):
    pairs = (size - 3) // 2
    require(size == 3 + 2 * pairs and pairs > 0, "Unexpected number of fields")
    mak = list(range(3, 3 + pairs))
    tree = list(range(3 + pairs, size))
    return dict(
        transfer=[0, 1] + mak,
        linear=[0],
        tree=[0, 2] + tree,
        chainsOnly=[0, 1],
        oldTreeOnly=[0, 2],
        pairsOnly=[0] + mak,
        pairTreeOnly=[0] + tree,
    )


def fit(b, H):
    """Nonnegative regularized score approximation, fit for all ablations."""
    n = len(b)
    prior = np.zeros(n)
    prior[1:3] = 0.5
    lam = np.full(n, 25.0)
    lam[:3] = [12, 8, 8]
    threshold = np.sqrt(np.maximum(H.diagonal(), 0))
    threshold[:3] = 0
    reward = b + lam * prior - threshold
    A = H + np.diag(lam)
    weights = {}
    for key, idx in columns(n).items():
        t = np.zeros(n)
        for iteration in range(2000):
            last = t.copy()
            for j in idx:
                t[j] = min(1.0, max(0.0, t[j] + (reward[j] - A[j] @ t) / A[j, j]))
            if np.max(np.abs(t - last)) < 1e-11:
                break
        else:
            raise ValueError("Coordinate maximization failed")
        # Check each coordinate at the boundary or at its conditional optimum.
        grad = reward - A @ t
        projected = np.clip(t + grad, 0, 1) - t
        require(np.max(abs(projected[idx])) < 1e-6, "Stationarity check failed")
        weights[key] = t
    return weights


def learn(history, part, size):
    b = np.zeros(size)
    H = np.zeros((size, size))
    for record in history:
        moments = record["training"][part]
        b += moments["b"]
        H += moments["H"]
    return fit(b, H)


def output(X, refs, coeffs):
    shift = X @ np.column_stack([coeffs[k] for k in TRIALS])
    v = np.clip(refs["ridge"][:, None] + shift.clip(-0.35, 0.35), -0.64, 0.64)
    return np.column_stack([v] + [refs[k] for k in NAMES[len(TRIALS) :]])


def stats(X, w, y):
    return X.T @ (y - w), X.T @ (X * w[:, None])


def grouped(d, mu, y, index, n_groups):
    return np.column_stack(
        [
            np.bincount(index, weights=v, minlength=n_groups)
            for v in [y, *(y[:, None] * d - mu[:, None] * np.expm1(d)).T]
        ]
    )


def batches(m, x, mu, y, old_fixed, rows, seen, old_active, weights, regional, weekly):
    n = regional.shape[0]
    size = weights["transfer"].size
    b, H = np.zeros(size), np.zeros((size, size))
    reg = data.regions()
    risk = {}
    j = 0
    for start in range(0, len(x), 65536):
        sl = slice(start, start + 65536)
        base = mu[sl]
        obs = y[sl]
        if rows is None:
            old = old_fixed[sl]
            area = reg[sl]
            raw = x[sl].astype(float)
        else:
            obj = rows[sl]
            old = old_fixed[obj["cell"]]
            area = reg[obj["cell"]]
            raw = x[sl].astype(float) / 32
            present = obj["z"][:, 24] == 32
            end = j + int(present.sum())
            part = seen[j:end]
            require(
                np.array_equal(part["cell"], obj["cell"][present])
                and np.array_equal(part["day"], obj["day"][present]),
                "Old mask mismatch",
            )
            require(
                np.array_equal(part["y"], obs[present])
                and np.max(abs(part["mu"] - base[present]), initial=0.0) < 1e-10,
                "Original labels or exposures changed",
            )
            old[present] = old_effect(old_active, part["x"])
            j = end
        anchor, mix, cart = pair_fields(m, raw)
        X, refs = predictor_parts(anchor, old, mix, cart)
        prediction = output(X, refs, weights)
        g, q = stats(X, base * np.exp(anchor), obs)
        b += g
        H += q
        regional += grouped(prediction, base, obs, area, n)
        if weekly is not None:
            if rows is not None:
                week = (obj["day"].astype(int) - data.daynum(2026)) // 7
                weekly["score"] += grouped(
                    prediction, base, obs, week, len(weekly["score"])
                )
                np.add.at(weekly["mu"], (week, obj["cell"]), -base)
                np.add.at(weekly["y"], (week, obj["cell"]), -obs)
            else:
                weekly["score"][:, 0] += weekly["y"][:, sl].sum(axis=1)
                weekly["score"][:, 1:] += weekly["y"][:, sl] @ prediction - weekly[
                    "mu"
                ][:, sl] @ np.expm1(prediction)
        for key, value in (("mixed", mix), ("cart", cart)):
            effect = 0.55 * value
            gram = effect.T @ (effect * (base * np.exp(anchor))[:, None])
            r = risk.setdefault(key, np.zeros(4))
            r[0] += np.trace(gram)
            r[1] += gram.sum() - np.trace(gram)
            r[2] += obs @ (refs[key] - anchor)
            r[3] += base @ (np.exp(anchor) - np.exp(refs[key]))
    if rows is not None:
        require(j == len(seen), "Missing old rows")
    return b, H, risk
