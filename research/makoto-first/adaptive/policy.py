"""Fisher scoring for conditional moves among past forecasts."""

import json
import subprocess

import numpy as np
import records as r

X = (np.array(np.unravel_index(np.arange(r.BINS), (16,) * 4)).T - 7.5) / 2
KINDS = ("ridge", "cart", "makoto", "withoutTime")


def moments(y):
    path = r.CACHE / f"moments-{y}.npz"
    if path.exists():
        with np.load(path, allow_pickle=False) as data:
            return data["fisher"], data["score"]
    M = np.zeros((r.BINS, 4, 4))
    E = np.zeros((r.BINS, 4))
    for h in r.H:
        for s in range(2):
            rows = r.get(h, y, s)
            g = rows["g"].astype(float) / 64
            idx = rows["bin"].astype(int)
            mass = rows["mass"] / 6
            err = (rows["y"] - rows["mass"]) / 6
            for j in range(4):
                E[:, j] += np.bincount(idx, weights=err * g[:, j], minlength=r.BINS)
                for k in range(j + 1):
                    M[:, j, k] += np.bincount(
                        idx, weights=mass * g[:, j] * g[:, k], minlength=r.BINS
                    )
    j, k = np.tril_indices(4, -1)
    M[:, k, j] = M[:, j, k]
    r.write(path, fisher=M, score=E)
    return M, E


def linear(x):
    out = np.zeros((len(x), 4, 20))
    for j in range(4):
        out[:, j, 5 * j : 5 * j + 5] = np.column_stack((np.ones(len(x)), x))
    return out


def summarize(x, w, e):
    """256 groups with equal expected information. No ties split by target."""
    v = w > 0
    assert np.all(e[~v] == 0)
    x, w, e = x[v], w[v], e[v]
    codes = r.earlier.morton(x, w)
    order = np.argsort(codes, kind="stable")
    left = np.r_[0, 1 + np.flatnonzero(np.diff(codes[order]))]

    def aggregate(a):
        return np.r_[0.0, np.cumsum(np.add.reduceat(a[order], left))]

    mass = aggregate(w)
    edges = np.linspace(0, mass[-1], 257)

    def split(a):
        return np.diff(np.interp(edges, mass, aggregate(a)))

    m = np.diff(edges)
    y = split(e)
    assert abs(y.sum() - e.sum()) < 1e-6 and m.min() > 0
    coords = [np.clip(split(w * d) / m, -4.0, 4.0) for d in x.T]
    return np.column_stack([*coords, np.clip(y / (m + 6.0), -2.0, 2.0)]).tolist()


def nonlinear(x, rules, kind):
    assert kind in ("makoto", "cart")
    families = ("cart",) if kind == "cart" else ("relu", "deep", "geometry")
    values = []
    for j, proposals in enumerate(rules):
        if proposals is None:
            continue
        cols = list(x.T)
        for name in families:
            block = proposals[name]
            if "units" in block:
                terms = cols.copy()
                for unit in block["units"]:
                    v = np.maximum(0, r.c.oldfit.form(unit, terms))
                    terms.append(v)
                    values.append((j, v))
            else:
                values.extend((j, v) for v in r.c.oldfit.features(block, cols))
    out = np.zeros((len(x), 4, len(values)))
    for k, (j, v) in enumerate(values):
        out[:, j, k] = v
    return out


def normal(u, m, e):
    a = u.reshape(-1, u.shape[-1])
    return a.T @ (m @ u).reshape(a.shape), a.T @ e.ravel()


def solve(u, m, e, d, kind):
    a, g = normal(u, m, e)
    proj = np.linalg.solve(a[:d, :d] + np.eye(d) * 1.0e-6, a[:d, d:])
    cov = a[d:, d:] - a[d:, :d] @ proj
    cov = (cov + cov.T) / 2.0
    strength = 3 if kind == "makoto" else 1
    penalty = strength * (
        16.0 + 1800.0 * np.maximum(0, cov.diagonal()) / np.trace(m.sum(axis=0))
    )
    alpha = np.linalg.solve(cov + np.diag(penalty), g[d:] - g[:d] @ proj)
    return dict(alpha=alpha.tolist(), remove=(proj @ alpha).tolist())


def fit(m, e, reduce=False):
    if reduce:
        m = m.copy()
        e = e.copy()
        m[:, 0, :] = m[:, :, 0] = e[:, 0] = 0
    active = m.trace(axis1=1, axis2=2) > 0.0
    x, m, e = X[active], m[active], e[active]
    u = linear(x)
    a, g = normal(u, m, e)
    beta = np.linalg.solve(
        a + np.diag(np.tile([70.0, 120.0, 120.0, 120.0, 120.0], 4)), g
    )
    residual = e - (m @ (u @ beta)[..., None])[..., 0]
    batch = [summarize(x, m[:, j, j], residual[:, j]) for j in range(int(reduce), 4)]
    rules = json.loads(
        subprocess.check_output(
            [r.earlier.BINARY], input=json.dumps(batch, allow_nan=False).encode()
        )
    )
    if reduce:
        rules = [None, *rules]
        assert np.all(beta[:5] == 0)
    assert len(rules) == 4
    model = dict(
        beta=beta.tolist(),
        rules=rules,
        information=m.sum(0).tolist(),
        active=int(active.sum()),
    )
    for kind in ["makoto"] if reduce else ["makoto", "cart"]:
        v = nonlinear(x, rules, kind)
        model[kind] = solve(np.concatenate((u, v), axis=-1), m, e, 20, kind)
    return model


def grids(model):
    u = linear(X)
    result = {}
    for part in ("all", "reduced"):
        item = model[part]
        affine = u @ item["beta"]
        if part == "all":
            result["ridge"] = (affine, None)
        for kind in ("cart", "makoto"):
            if kind in item:
                z = item[kind]
                learned = (
                    nonlinear(X, item["rules"], kind) @ z["alpha"] - u @ z["remove"]
                )
                result["withoutTime" if part == "reduced" else kind] = (affine, learned)
    return result


def logmove(rows, functions):
    affine, learned = functions
    idx = rows["bin"]
    g = rows["g"].astype(float) / 64
    log = 0.65 * np.einsum("ij,ij->i", g, affine[idx])
    if learned is not None:
        log += 0.40 * np.einsum("ij,ij->i", g, learned[idx]).clip(-0.30, 0.30)
    return log.clip(-0.42, 0.42)


def modelpath(y):
    return r.OUT / f"model-{y}.json"


def train(phase):
    if phase != "dev" and not r.LOCK.exists():
        raise ValueError("Missing development choice")
    years = r.PHASES[phase]
    M = np.zeros((r.BINS, 4, 4))
    E = np.zeros((r.BINS, 4))
    for y in range(2010, years[-1] + 1, 2):
        m, e = moments(y - 2)
        M += m
        E += e
        if y in years:
            model = dict(
                year=y, lastBlock=y - 2, all=fit(M, E), reduced=fit(M, E, True)
            )
            r.c.save(modelpath(y), model)
            print("fitted", y, model["all"]["active"], flush=True)
