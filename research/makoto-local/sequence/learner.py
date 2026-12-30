"""Conditional Fisher scoring on every observed and empty dynamic row."""

from concurrent.futures import ProcessPoolExecutor
import json
import subprocess
import sys
import numpy as np
import trail as t

BINARY = t.o.previous.BINARY
M = t.K + 1
COORDS = np.column_stack(np.unravel_index(np.arange(t.BINS), (16,) * 4)) * 0.5 - 3.5
FAMILIES = ("ridge", "cart", "makoto", "noHistory")
STRENGTHS = {"half": 0.5, "full": 1.0}
NAMES = tuple(
    f"sequence-{choice}-{method}" for choice in STRENGTHS for method in FAMILIES
)


def path(y):
    return t.CACHE / f"moments-{y}.npz"


def modelpath(y):
    return t.OUT / f"model-{y}.json"


def arrays():
    return np.zeros((M, M)), np.zeros(M), np.zeros((len(t.GROUPS), t.BINS, M + 1))


def add(rows, A, g, hist):
    ids = rows["state"].copy()
    x = np.column_stack((np.ones(len(rows)), t.decode(ids)))
    w = rows["mass"] / 6
    e = (rows["n"] - rows["mass"]) / 6
    weighted = x * w[:, None]
    A += x.T @ weighted
    g += x.T @ e
    values = np.column_stack((weighted, e)).T.copy()
    for j, axes in enumerate(t.GROUPS):
        codes = t.index(ids, axes).astype(int)
        for k, v in enumerate(values):
            hist[j, :, k] += np.bincount(codes, v, minlength=t.BINS)


def moments(y):
    assert y in (t.HISTORY, *sum(t.PHASES.values(), ())) and (
        y < 2014 or t.LOCK.exists()
    )
    A, g, hist = arrays()
    for h in t.DAYS:
        assert t.a.ledger(h, y)[-1]["ends"] <= t.a.daynum(y + 2)
        for s in range(2):
            rows = t.inputs(h, y, s)
            for j in range(0, len(rows), 131072):
                add(rows[j : j + 131072], A, g, hist)
    for h in hist:
        np.testing.assert_allclose(h.sum(0), np.r_[A[0], g[0]], rtol=0, atol=1.0e-7)
    t.write(path(y), A=A, g=g, hist=hist)
    print("moments", y, round(A[0, 0], 3), flush=True)


def basis(points, rule, kind):
    z = np.column_stack((np.ones(len(points)), points))
    return t.activity.basis([rule], [(0, 1, 2, 3)], z, kind)


def solve(A, g, hist, rule, kind):
    valid = hist[:, 0] > 0
    phi = basis(COORDS[valid], rule, kind)
    cross = hist[valid, : len(A)].T @ phi
    proj = np.linalg.solve(A + np.eye(len(A)) * 1.0e-6, cross)
    cov = phi.T @ (hist[valid, :1] * phi) - cross.T @ proj
    cov = 0.5 * (cov + cov.T)
    residual = hist[valid, -1] @ phi - g @ proj
    scale = 3.0 if kind == "makoto" else 1.0
    penalty = scale * (55.0 + 3800.0 * np.maximum(0.0, cov.diagonal()) / A[0, 0])
    alpha = np.linalg.solve(cov + np.diag(penalty), residual)
    return dict(alpha=alpha.tolist(), remove=(proj @ alpha).tolist())


def fit(A, g, hist, reduced):
    if reduced:
        A, g, hist = A[:7, :7], g[:7], hist[:2]
    d = len(A)
    # Penalize slope in units of exposure-weighted dispersion with a floor.
    center = A[0, 1:] / A[0, 0]
    var = np.maximum(0.0, A.diagonal()[1:] / A[0, 0] - center**2)
    penalty = np.diag(np.r_[0.0, 140.0 + 450.0 * var])
    penalty += 850.0 * np.outer(np.r_[1.0, center], np.r_[1.0, center])
    beta = np.linalg.solve(A + penalty, g)
    batch = []
    for h in hist:
        valid = h[:, 0] > 0
        partial = h[valid, -1] - h[valid, :d] @ beta
        # Weighted group target = residual score / (exposure + three).
        batch.append(
            t.activity.compressed(COORDS[valid], h[valid, 0] / 3, partial / 3, "mark")
        )
    rules = json.loads(
        subprocess.check_output(
            [BINARY], input=json.dumps(batch, allow_nan=False).encode()
        )
    )
    assert len(rules) == len(hist)
    model = dict(beta=beta.tolist(), rules=rules)
    for kind in ("makoto", "cart"):
        if kind == "cart" and reduced:
            continue
        model[kind] = [
            solve(A, g, h, rule, kind) for h, rule in zip(hist, rules, strict=True)
        ]
    return model


def train(phase):
    if phase != "dev" and not t.LOCK.exists():
        raise ValueError("Missing development lock")
    years = t.PHASES[phase]
    missing = [y for y in range(t.HISTORY, years[-1], 2) if not path(y).exists()]
    if missing:
        with ProcessPoolExecutor(4) as pool:
            list(pool.map(moments, missing))
    A, g, hist = arrays()
    for y in range(t.HISTORY + 2, years[-1] + 1, 2):
        with np.load(path(y - 2)) as z:
            A += z["A"]
            g += z["g"]
            hist += z["hist"]
        if y in years:
            model = dict(
                year=y,
                through=y - 1,
                mass=float(A[0, 0]),
                groups=t.GROUPS,
                fields=t.FIELDS,
                history=fit(A, g, hist, False),
                current=fit(A, g, hist, True),
            )
            t.c.save(modelpath(y), model)
            print("fit", y, flush=True)


def compile_lookups(model):
    result = {}
    for part in ("history", "current"):
        m = model[part]
        for kind in ("cart", "makoto"):
            if kind not in m:
                continue
            tables = []
            b = np.array(m["beta"])
            subtract = np.zeros(len(b))
            for rule, weights in zip(m["rules"], m[kind], strict=True):
                tables.append(basis(COORDS, rule, kind) @ weights["alpha"])
                subtract += weights["remove"]
            name = "noHistory" if part == "current" else kind
            result[name] = (b, subtract, np.array(tables))
    return result


def adjustments(rows, lookup):
    ids = rows["state"].copy()
    x = np.column_stack((np.ones(len(ids)), t.decode(ids)))
    ix = [t.index(ids, g) for g in t.GROUPS]
    outputs = {}
    for name, (beta, subtract, tables) in lookup.items():
        u = x[:, : len(beta)]
        base = 0.70 * (u @ beta).clip(-0.65, 0.65)
        if name == "makoto":
            outputs["ridge"] = base.copy()
        extra = -(u @ subtract)
        for j, table in enumerate(tables):
            extra += table[ix[j]]
        outputs[name] = (base + 0.42 * extra.clip(-0.45, 0.45)).clip(-0.58, 0.58)
    return np.column_stack(
        [strength * outputs[k] for strength in STRENGTHS.values() for k in FAMILIES]
    )


if __name__ == "__main__":
    phase = sys.argv[1]
    if phase != "dev":
        import seal_sequence

        seal_sequence.check()
    train(phase)
