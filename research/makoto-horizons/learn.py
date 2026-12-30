"""Forecast recurrence by learning shared spatial functions across all three scales."""

import json
import subprocess
import sys
import time

import numpy as np

from common import CACHE, HERE, LOCK, N, OUT, a, oldfit, parallel, read, save, years
from spatial import GROUPS

BINARY = HERE / "shapes/target/release/shapes"
HEADS = ("first", "extra", "direct")
FAMILIES = ("ridge", "cart", "makoto")
MODES = ("separate", "direct")
APPROACHES = tuple(f"{kind}-{family}" for kind in MODES for family in FAMILIES)
LIMIT = 0.47
CHUNK = 32768


def load(y):
    with np.load(CACHE / f"spatial-{y}.npz") as data:
        if data["last"] >= a.daynum(y) - 2:
            raise ValueError("history after cutoff")
        return data["x"].astype(float)


def trail(y):
    if y >= 2014 and not LOCK.exists():
        raise ValueError("Missing study choice")
    blocks = range(2004, y, 2)
    inputs = []
    mass = []
    for b in blocks:
        assert max(a.ledger(h, b)[-1]["ends"] for h in (1, 7, 30)) <= a.daynum(y)
        inputs.append(load(b))
        with np.load(CACHE / f"mass-{b}.npz") as values:
            mass.append(values["mass"])
    return np.vstack(inputs), np.vstack(mass)


def standard(x, center, sd):
    return np.rint((x - center) / sd * 32).clip(-128, 128) / 32


def linear(x, m, n):
    total = m.sum()
    center = m @ x / total
    sd = np.sqrt(np.maximum(m @ (x * x) / total - center**2, 0.0001))
    z = standard(x, center, sd)
    x = np.column_stack((np.ones(len(m)), z))
    # Ridge with stronger shrinkage for rarer extra-count observations.
    penalty = np.full(x.shape[1], 700.0)
    penalty[0] = 2200.0
    beta = np.zeros(len(penalty))
    kernel = x.T @ (x * m[:, None])
    precondition = np.linalg.inv(kernel + np.diag(penalty))
    grad = n @ x
    best = 0.0
    for step in range(12):
        eta = x @ beta
        w = m * np.exp(np.clip(eta, -0.6, 0.6))
        change = precondition @ (grad - w @ x - beta * penalty)
        for shrink in (1.0, 0.5, 0.25, 0.125, 0.0625, 0.03125):
            b = beta + shrink * change
            t = (x @ b).clip(-0.6, 0.6)
            score = n @ t - m @ np.expm1(t) - 0.5 * (b * penalty) @ b
            if score > best:
                beta = b
                best = score
                break
        else:
            break
        if np.max(abs(change)) < 1e-7:
            break
    w = m * np.exp(np.clip(x @ beta, -0.6, 0.6))
    return (
        x,
        w,
        dict(
            center=center.tolist(),
            sd=sd.tolist(),
            beta=beta.tolist(),
            expected=float(total),
            observed=float(n.sum()),
            objective=float(best),
            steps=step + 1,
        ),
    )


def morton(z, weight):
    # Interleave marginal weighted ranks. The final ordering depends on inputs and
    # fitted exposure, never on the observed count within a rank tie.
    code = np.zeros(len(z), dtype=np.int64)
    for j in range(4):
        idx = (z[:, j] * 32 + 128).astype(int)
        f = np.bincount(idx, weights=weight, minlength=257)
        rank = (
            np.floor((np.cumsum(f) - 0.5 * f) * 1024 / f.sum())
            .astype(np.int64)
            .clip(0, 1023)
        )
        spread = sum(((rank >> k) & 1) << (4 * k + j) for k in range(10))
        code += spread[idx]
    return code


def grouped(z, w, n):
    codes = morton(z, w)
    order = np.argsort(codes, kind="stable")
    left = np.r_[0, 1 + np.flatnonzero(np.diff(codes[order]))]

    def aggregate(a):
        return np.r_[0.0, np.cumsum(np.add.reduceat(a[order], left))]

    mass = aggregate(w)
    edges = np.linspace(0, mass[-1], 257)

    def split(a):
        return np.diff(np.interp(edges, mass, aggregate(a)))

    m = np.diff(edges)
    y = split(n)
    assert abs(y.sum() - n.sum()) < 1e-6 and m.min() > 0
    x = [np.clip(split(w * d) / m, -4.0, 4.0) for d in z.T]
    return np.column_stack([*x, np.log((y + 6) / (m + 6)).clip(-2.0, 2.0)]).tolist()


def basis(rules, x, kind):
    families = ("cart",) if kind == "cart" else ("relu", "deep", "geometry")
    values = []
    for axes, proposals in zip(GROUPS, rules, strict=True):
        cols = [x[:, i + 1] for i in axes]
        for name in families:
            block = proposals[name]
            if "units" in block:
                terms = list(cols)
                for unit in block["units"]:
                    v = np.maximum(0, oldfit.form(unit, terms))
                    terms.append(v)
                    values.append(v)
            else:
                values.extend(oldfit.features(block, cols))
    return np.column_stack(values) if values else np.zeros((len(x), 0))


def solve(rules, x, w, n, kind):
    # Eliminate the full linear span and solve for all the learned columns
    # together. Multiplying the penalty by family count accounts for the
    # three blocks of redundant terms in Makoto and the single tree in CART.
    gram = None
    for i in range(0, len(x), CHUNK):
        sl = slice(i, i + CHUNK)
        u = np.column_stack([x[sl], basis(rules, x[sl], kind)])
        if gram is None:
            gram = np.zeros((u.shape[1], u.shape[1]))
            g = np.zeros(len(gram))
        gram += u.T @ (w[sl, None] * u)
        g += (n[sl] - w[sl]) @ u
    d = x.shape[1]
    proj = np.linalg.solve(gram[:d, :d] + np.eye(d) * 1e-6, gram[:d, d:])
    cov = gram[d:, d:] - gram[d:, :d] @ proj
    cov = (cov + cov.T) / 2.0
    strength = 3 if kind == "makoto" else 1
    penalty = strength * (25.0 + 3200.0 * np.maximum(cov.diagonal(), 0.0) / w.sum())
    coefficients = np.linalg.solve(cov + np.diag(penalty), g[d:] - g[:d] @ proj)
    return dict(alpha=coefficients.tolist(), remove=(proj @ coefficients).tolist())


def fit(item):
    y, head = item
    t = time.monotonic()
    raw, stats = trail(y)
    if head == "direct":
        m = stats[:, :2].sum(1)
        n = stats[:, 2:].sum(1)
    else:
        j = HEADS.index(head)
        m = stats[:, j]
        n = stats[:, j + 2]
    x, w, fitted = linear(raw, m, n)
    del raw
    batch = [grouped(x[:, np.array(axes) + 1], w, n) for axes in GROUPS]
    rules = json.loads(
        subprocess.check_output([BINARY], input=json.dumps(batch).encode())
    )
    assert len(rules) == len(GROUPS)
    fitted.update(year=y, head=head, lastBlock=y - 2, rows=len(x), rules=rules)
    for kind in ("cart", "makoto"):
        fitted[kind] = solve(rules, x, w, n, kind)
    save(OUT / f"fits/{y}-{head}.json", fitted)
    print("fit", y, head, len(x), round(time.monotonic() - t, 1), flush=True)


def apply(record, z):
    x = np.column_stack([np.ones(len(z)), standard(z, record["center"], record["sd"])])
    linear = (x @ record["beta"]).clip(-0.6, 0.6)
    result = [linear]
    for k in ("cart", "makoto"):
        u = record[k]
        nonlinear = basis(record["rules"], x, k) @ u["alpha"] - x @ u["remove"]
        result.append(linear + np.clip(nonlinear, -0.32, 0.32))
    return np.exp(np.clip(0.65 * np.column_stack(result), -LIMIT, LIMIT))


def ratios(y):
    z = load(y)
    result = []
    for head in HEADS:
        r = read(OUT / f"fits/{y}-{head}.json")
        if (
            r["year"] != y
            or r["lastBlock"] != y - 2
            or r["head"] != head
            or r["rows"] != (y - 2004) // 2 * N
        ):
            raise ValueError("wrong model")
        result.append(apply(r, z))
    return np.ascontiguousarray(np.column_stack(result))


if __name__ == "__main__":
    parallel(fit, [(y, k) for y in years(sys.argv[1]) for k in HEADS])
