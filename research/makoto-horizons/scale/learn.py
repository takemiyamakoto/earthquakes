"""Pooled Fisher update and Makoto Learn searches in the cross-horizon study."""

import json
import subprocess
import numpy as np

import fields as f
import model as rules

FAMILY = dict(deep=0.4, relu=0.3, geometry=0.3)
AXIS = np.arange(-4 * f.STEP, 4 * f.STEP + 1) / f.STEP
POINTS = np.column_stack((np.repeat(AXIS, f.SIZE), np.tile(AXIS, f.SIZE)))
MODES = ("local", "global")
METHODS = ("mix", "ridge", "cart", "noDaily")


def gram(hist):
    a = np.zeros((f.DIM + 1, f.DIM + 1))
    b = np.zeros(f.DIM + 1)
    a[0, 0] = hist[0, :, 0].sum()
    a[0, 1:] = hist[0, :, 2:].sum(0)
    b[0] = hist[0, :, 1].sum() - a[0, 0]
    for p, r in enumerate(hist):
        sl = slice(2 * p + 1, 2 * p + 3)
        a[sl, 0] = POINTS.T @ r[:, 0]
        a[sl, 1:] = POINTS.T @ r[:, 2:]
        b[sl] = POINTS.T @ (r[:, 1] - r[:, 0])
    np.testing.assert_allclose(a, a.T, rtol=0, atol=1e-6)
    return (a + a.T) / 2, b


def linear(hist, reduced):
    a, b = gram(hist)
    penalty = np.full(len(b), 250.0)
    penalty[0] = 10.0
    keep = np.ones(len(b), dtype=bool)
    keep[1:3] = not reduced
    k = a + np.diag(penalty)
    beta = np.zeros(len(b))
    beta[keep] = np.linalg.solve(k[keep][:, keep], b[keep])
    np.testing.assert_allclose((k @ beta)[keep], b[keep], rtol=0, atol=1e-7)
    return beta


def lattice(v):
    a = np.zeros((257, 257))
    a[::2, ::2] = v.reshape(f.SIZE, f.SIZE)
    return a


def learn(hist, year, reduced):
    beta = linear(hist, reduced)
    pairs = []
    batch = []
    for p, item in enumerate(hist):
        if reduced and p == 0:
            continue
        m = item[:, 0]
        n = item[:, 1]
        pred = m * (1 + beta[0]) + item[:, 2:] @ beta[1:]
        # Nonnegative exposure is needed only for the equal-exposure discovery groups.
        batch.append(rules.groups(lattice(pred.clip(0.05 * m, 3 * m)), lattice(n)))
        pairs.append((p, lattice(m), lattice(n + m - pred)))
    found = json.loads(
        subprocess.check_output([rules.BIN], input=json.dumps(batch).encode())
    )
    fitted = [
        dict(
            axes=[2 * p, 2 * p + 1],
            fits={k: rules.fit_rule(v, w, n) for k, v in g.items()},
        )
        for (p, w, n), g in zip(pairs, found, strict=True)
    ]
    return dict(
        year=year,
        history=list(range(2000, year, 2)),
        reduced=reduced,
        beta=beta.tolist(),
        fields=fitted,
    )


def fit(year):
    assert year < 2014 or f.LOCK.exists()
    hist = f.table(year)
    result = {
        key: learn(hist, year, flag)
        for key, flag in (("full", False), ("reduced", True))
    }
    f.data.save(f.OUT / f"model-{year}.json", result)
    return result


def lookup(m):
    out = np.zeros((f.NP, f.SIZE * f.SIZE, 2))
    for pair in m["fields"]:
        i = pair["axes"][0] // 2
        for k, v in pair["fits"].items():
            a = rules.response(v, *POINTS.T)
            if k == "cart":
                out[i, :, 1] = a
            else:
                out[i, :, 0] += FAMILY[k] * a
    return out


def forecast(z, full, reduced):
    codes = f.indices(z)

    def parts(block):
        beta, grid = block
        a = z @ (beta[1:] / f.STEP)
        b = grid[np.arange(f.NP), codes].sum(axis=1)
        return a, b

    # A uniform intercept has no effect after normalization and is left out.
    a, b = parts(full)
    miss, v = parts(reduced)
    a0 = 0.8 * a
    missing = 0.8 * miss + 0.4 * v[:, 0]
    logits = np.column_stack((a0 + 0.4 * b[:, 0], a0, a0 + 0.4 * b[:, 1], missing))
    return logits.clip(-0.50, 0.50)


def normalize(m, r, region=None):
    if region is None:
        return r * (m.sum() / (m @ r))
    expected = np.bincount(region, m)
    factors = np.zeros_like(r)
    for j, w in enumerate(r.T):
        current = np.bincount(region, m * w)
        ratio = np.divide(
            expected, current, out=np.ones_like(expected), where=current > 0
        )
        factors[:, j] = w * ratio[region]
    return factors


def daily(model):
    return tuple(
        (np.asarray(model[k]["beta"]), lookup(model[k])) for k in ("full", "reduced")
    )
