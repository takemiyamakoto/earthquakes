"""Pairwise residual discovery. All learning uses completed earlier blocks."""

import json
import os
import subprocess
import sys
import time
from concurrent.futures import ProcessPoolExecutor

import numpy as np

from archive import (
    HOME,
    OUT,
    POOL,
    TRIALS,
    SCENARIOS,
    PHASES,
    HORIZONS,
    table,
    fixed,
    dynamic,
    ledger,
    daynum,
    save,
    read,
    DECISION,
)

BIN = HOME / "directions/target/release/directions"
PAIRS = {
    "dynamic": [
        (0, 2),
        (6, 7),
        (1, 20),
        (13, 23),
        (4, 12),
        (0, 16),
        (22, 21),
        (11, 14),
        (5, 15),
        (3, 10),
    ],
    "fixed": [(0, 13), (3, 7), (5, 12), (14, 15), (1, 8), (10, 11), (2, 9), (4, 6)],
}
FAMILIES = ("cart", "geometry", "deep", "relu")
CHUNK = 131072


def samples(h, y, part, s):
    if part == "dynamic":
        a = dynamic(h, y, s)
        assert a["day"].min() >= daynum(y) and int(a["day"].max()) + h <= daynum(y + 2)
        return a["z"].astype(float) / 32, a["mu"].copy(), a["n"].astype(float)
    assert part == "fixed"
    a = fixed(h, y, s)
    b = table("background", h, y)
    return b["x"].astype(float), a[:, 0].copy(), a[:, 1].copy()


def training(h, y, part):
    xs, ms, ys = [], [], []
    for b in range(2000, y, 2):
        assert ledger(h, b)[-1]["ends"] <= daynum(y)
        for s in (0, 1):
            x, m, n = samples(h, b, part, s)
            if part == "dynamic":
                xs.append((x * 32).astype(np.int8))
            elif s == 0:
                xs.append(x)
            if part == "fixed" and s == 1:
                ms[-1] += m * 0.5
                ys[-1] += n * 0.5
            else:
                ms.append(0.5 * m)
                ys.append(0.5 * n)
    return np.concatenate(xs), np.concatenate(ms), np.concatenate(ys)


def chunks(n):
    for i in range(0, n, CHUNK):
        yield slice(i, i + CHUNK)


def standardized(x, m):
    return (
        np.rint((x - np.asarray(m["center"])) / np.asarray(m["sd"]) * 32)
        .clip(-128, 128)
        .astype(np.int16)
    )


def design(a):
    x = np.empty((len(a), a.shape[1] + 1))
    x[:, 0] = 1.0
    np.multiply(a, 1 / 32, out=x[:, 1:])
    return x


def ridge(raw, mu, n, part):
    v = 32 if part == "dynamic" else 1
    p = raw.shape[1]
    total = float(mu.sum())
    sums = np.zeros((2, p))
    for sl in chunks(len(n)):
        x = raw[sl].astype(float) / v
        sums[0] += mu[sl] @ x
        sums[1] += mu[sl] @ (x * x)
    center = sums[0] / total
    sd = np.sqrt(np.maximum(sums[1] / total - center**2, 1e-10))
    m = dict(
        center=center.tolist(),
        sd=sd.tolist(),
        expected=total,
        observed=float(n.sum()),
        rows=len(n),
    )
    z = np.empty(raw.shape, np.int16)
    a = np.zeros((p + 1, p + 1))
    g = np.zeros(p + 1)
    for sl in chunks(len(n)):
        z[sl] = standardized(raw[sl].astype(float) / v, m)
        x = design(z[sl])
        a += x.T @ (x * mu[sl, None])
        g += n[sl] @ x
    penalty = np.full(p + 1, 120.0)
    penalty[0] = 50.0
    pre = np.linalg.inv(a + np.diag(penalty))
    beta = np.zeros(p + 1)
    eta = np.empty(len(n))
    trace = []
    best = beta
    for step in range(14):
        for sl in chunks(len(n)):
            eta[sl] = design(z[sl]) @ beta
        clipped = np.clip(eta, -0.8, 0.8)
        w = mu * np.exp(clipped)
        value = float(n @ clipped + total - w.sum() - 0.5 * (beta * penalty) @ beta)
        if trace and value < trace[-1]:
            beta = (best + beta) / 2
            continue
        best = beta
        trace.append(value)
        if step == 13 or len(trace) > 1 and trace[-1] - trace[-2] < 1e-6:
            break
        gradient = g - beta * penalty
        w[abs(eta) > 0.8] = n[abs(eta) > 0.8]
        for sl in chunks(len(n)):
            gradient -= w[sl] @ design(z[sl])
        beta = beta + pre @ gradient
    for sl in chunks(len(n)):
        eta[sl] = design(z[sl]) @ best
    m.update(beta=best.tolist(), trace=trace)
    return m, z, mu * np.exp(np.clip(eta, -0.8, 0.8))


def bins(mass):
    # Fraction of each predictor bin assigned to each of 16 equal-mass bins.
    end = np.cumsum(mass)
    edges = np.linspace(0, end[-1], 17)
    hit = np.minimum(edges[1:, None], end) - np.maximum(edges[:-1, None], end - mass)
    return np.maximum(hit, 0) / np.where(mass > 0, mass, 1.0)


def groups(w, n):
    z = np.arange(-128, 129) / 32
    out = []
    # Narrow responses keep scarce tail observations from dominating the search.
    for a in bins(w.sum(axis=1)):
        ws = a @ w
        b = bins(ws)
        m = b @ ws
        assert np.allclose(m, w.sum() / 256, atol=1e-8)
        x1 = b @ ((z * a) @ w) / m
        x2 = b @ (ws * z) / m
        e = b @ (a @ n)
        out.extend(
            np.c_[
                x1.clip(-4, 4), x2.clip(-4, 4), np.log((e + 3) / (m + 3)).clip(-2, 2)
            ].tolist()
        )
    return out


def form(f, cols):
    return f["b"] + sum(w * x for w, x in zip(f["w"], cols, strict=True))


def slots(tree, cols):
    if isinstance(tree, int):
        return tree
    test = form(tree["a"], cols)
    if tree["b"] is not None:
        test = np.maximum(test, form(tree["b"], cols))
    return np.where(
        test <= tree["cut"], slots(tree["left"], cols), slots(tree["right"], cols)
    )


def features(basis, cols):
    if "units" in basis:
        v = list(cols)
        for unit in basis["units"]:
            v.append(np.maximum(0, form(unit, v)))
        return v[2:]
    tr = basis["tree"]
    if tr is None:
        return []

    def count(node):
        return (
            1 if isinstance(node, int) else count(node["left"]) + count(node["right"])
        )

    ix = slots(tr, cols)
    return [(ix == i).astype(float) for i in range(count(tr))]


def fit_rule(basis, w, n):
    # Residualize against the intercept and both input slopes, exactly on the fitted lattice.
    i, j = np.nonzero(w)
    t = features(basis, [(i - 128) / 32, (j - 128) / 32])
    if not t:
        return dict(basis=basis, alpha=[], subtract=[0.0, 0.0, 0.0])
    x = np.c_[np.ones(len(i)), (i - 128) / 32, (j - 128) / 32]
    u = np.column_stack(t)
    weight = w[i, j]
    wx = x.T * weight
    projection = np.linalg.solve(wx @ x + 1e-7 * np.eye(3), wx @ u)
    residual = u - x @ projection
    gram = (residual.T * weight) @ residual
    penalty = 16 + 1200 * gram.diagonal() / weight.sum()
    alpha = np.linalg.solve(gram + np.diag(penalty), residual.T @ (n[i, j] - weight))
    return dict(
        basis=basis, alpha=alpha.tolist(), subtract=(projection @ alpha).tolist()
    )


def train(h, y, part):
    start = time.monotonic()
    raw, mu, n = training(h, y, part)
    model, z, w = ridge(raw, mu, n, part)
    del raw, mu
    sources = []
    for i, j in PAIRS[part]:
        a = np.zeros(257**2)
        b = np.zeros_like(a)
        for sl in chunks(len(z)):
            index = (z[sl, i].astype(np.int32) + 128) * 257 + (z[sl, j] + 128)
            a += np.bincount(index, weights=w[sl], minlength=a.size)
            b += np.bincount(index, weights=n[sl], minlength=b.size)
        assert abs(a.sum() - w.sum()) < 1e-7 and abs(b.sum() - n.sum()) < 1e-7
        sources.append((a.reshape(257, 257), b.reshape(257, 257)))
    del w, n, z
    batch = [groups(*src) for src in sources]
    response = json.loads(
        subprocess.check_output([BIN], input=json.dumps(batch).encode())
    )
    pairs = []
    for axes, src, rules in zip(PAIRS[part], sources, response, strict=True):
        pairs.append(
            dict(
                axes=axes,
                rules={name: fit_rule(rules[name], *src) for name in FAMILIES},
            )
        )
    model.update(pairs=pairs, year=y, horizon=h, part=part, lastBlock=y - 2)
    save(OUT / f"models/{h}-{y}-{part}.json", model)
    print(
        "fit", h, y, part, model["rows"], round(time.monotonic() - start, 1), flush=True
    )
    return model


def response(rule, x, y):
    o = rule["subtract"]
    val = -o[0] - o[1] * x - o[2] * y
    for a, g in zip(rule["alpha"], features(rule["basis"], [x, y]), strict=True):
        val += a * g
    return np.clip(val, -0.3, 0.3)


def predict(model, raw):
    z = standardized(raw, model)
    anchor = (design(z) @ model["beta"]).clip(-0.8, 0.8)
    out = {name: np.zeros(len(z)) for name in FAMILIES}
    for pair in model["pairs"]:
        i, j = pair["axes"]
        # Evaluate each lattice location only once, including both clipped endpoints.
        index = (z[:, i].astype(np.int32) + 128) * 257 + (z[:, j] + 128)
        values = np.flatnonzero(np.bincount(index))
        x, y = (values // 257 - 128) / 32, (values % 257 - 128) / 32
        lookup = np.empty(257**2)
        for k, rule in pair["rules"].items():
            lookup[values] = response(rule, x, y)
            out[k] += lookup[index]
    out["mixed"] = 0.4 * out["deep"] + 0.3 * out["relu"] + 0.3 * out["geometry"]
    return dict(
        ridge=0.8 * anchor,
        **{
            k: 0.8 * np.clip(anchor + 0.55 * np.clip(v, -0.55, 0.55), -0.8, 0.8)
            for k, v in out.items()
        },
    )


def fit(h, y):
    assert y < 2014 or DECISION.exists()
    gains = {name: {} for name in SCENARIOS}
    n = [0, 0]
    for part in PAIRS:
        file = OUT / f"models/{h}-{y}-{part}.json"
        m = (
            read(file)
            if file.exists() and not os.getenv("REFIT")
            else train(h, y, part)
        )
        for s, scenario in enumerate(SCENARIOS):
            x, mu, obs = samples(h, y, part, s)
            forecasts = predict(m, x)
            n[s] += obs.sum()
            gains[scenario][part] = {
                k: float(obs @ v - mu @ np.expm1(v)) for k, v in forecasts.items()
            }
    assert n[0] == n[1] == sum(d["n"] for d in ledger(h, y))
    save(OUT / f"gains/{h}-{y}.json", gains)


def select():
    totals = {k: np.zeros(2) for k in TRIALS}
    n = 0
    for y in PHASES["dev"]:
        g = read(OUT / f"gains/1-{y}.json")
        n += sum(d["n"] for d in ledger(1, y))
        for s, scenario in enumerate(SCENARIOS):
            for k in totals:
                totals[k][s] += sum(p[k] for p in g[scenario].values())
    scores = {k: list(v / n) for k, v in totals.items()}
    return {"chosen": max(POOL, key=lambda k: min(scores[k])), "daily": scores, "n": n}


if __name__ == "__main__":
    phase = sys.argv[1]
    if phase != "dev":
        subprocess.run([sys.executable, HOME / "study.py", "check"], check=True)
    with ProcessPoolExecutor(int(os.getenv("JOBS", 4))) as pool:
        jobs = [pool.submit(fit, h, y) for h in HORIZONS for y in PHASES[phase]]
        for job in jobs:
            job.result()
    if phase == "dev":
        print(select())
