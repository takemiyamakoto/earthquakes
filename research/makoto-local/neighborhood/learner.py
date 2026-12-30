"""Fit an exact complementary log-log likelihood from compressed empty exposures."""

import json
import subprocess
import numpy as np

import circles as c

# Inputs are on fixed discrete scales. A continuous offset retains the variation
# within each bin. The coefficient fit sees every query in the global panel.
FIELDS = (
    "log2Exposure",
    "log2Days",
    "log2Relative",
    "largestShare",
    "exposurePerEvent",
    "deepShare",
    "report",
    "elevated",
)
GROUPS = ((0, 1, 2, 3), (0, 2, 4, 7), (0, 3, 4, 5), (1, 2, 6, 7), (1, 4, 5, 6))
LIMIT = 49 * 65536
WEIGHT = 1 / 6


def codes(keys, lam):
    level = np.rint(np.log2(lam.astype(float))).clip(-40, 8).astype(np.int32) + 40
    return 65536 * level + keys


def unpack(code, h):
    top = code // 65536
    a, b, d, e, f, g = np.unravel_index(code % 65536, (16, 8, 8, 4, 8, 2))
    assert max(f) <= 4
    return np.column_stack(
        (top - 40, np.full(len(top), np.log2(h)), a - 5, b, d, e, f, g)
    ).astype(float)


def group(y):
    rows = []
    for h in c.DAYS:
        days = c.o.a.ledger(h, y)
        assert days[-1]["ends"] <= c.o.a.daynum(y + 2)
        with np.load(c.path(y, h)) as f:
            z = f["n"][:, : c.N] > 0
            assert f["t"][-1] + h == days[-1]["ends"]
            keys = f["keys"][:, :, : c.N]
            lam = f["hazard"][:, :, : c.N]
        code = codes(keys, lam)
        used = np.broadcast_to(z, lam.shape)
        negative = np.bincount(code[~used], weights=lam[~used], minlength=LIMIT)
        ix = np.flatnonzero(negative)
        x = np.r_[ix, code[used]]
        base = np.r_[negative[ix], lam[used]]
        assert np.isclose(base.sum(), lam.sum(dtype=float), atol=1e-8, rtol=0)
        rows.append((unpack(x, h), base, np.arange(len(base)) >= len(ix)))
    return tuple(np.concatenate(col) for col in zip(*rows, strict=True))


def objective(eta, base, positive):
    r = base * np.exp(eta)
    u = r[positive]
    a = -np.expm1(-u)
    value = np.log(a).sum() - r[~positive].sum()
    grad = -r
    # Observed information for occupied queries. h=u/(exp(u)-1).
    h = u * np.exp(-u) / a
    grad[positive] = h
    information = r.copy()
    information[positive] = h * (u / a - 1)
    assert np.all(information >= 0)
    return value * WEIGHT, grad * WEIGHT, information * WEIGHT


def linear(raw, m, z):
    # Historical exposure determines standardization before outcomes are used.
    avg = m @ raw / m.sum()
    sd = np.sqrt(np.maximum(1.0e-4, m @ np.square(raw) / m.sum() - avg**2))
    x = design(raw, avg, sd)
    beta = np.zeros(x.shape[1])
    penalty = np.full(len(beta), 100.0)
    penalty[0] = 20.0
    for j in range(18):
        score, g, w = objective(x @ beta, m, z)
        old = score - 0.5 * (penalty * beta) @ beta
        shift = np.linalg.solve(
            x.T @ (w[:, None] * x) + np.diag(penalty), g @ x - penalty * beta
        )
        for step in 2.0 ** (-np.arange(12)):
            next_beta = beta + step * shift
            value = (
                objective(x @ next_beta, m, z)[0]
                - 0.5 * (penalty * next_beta) @ next_beta
            )
            if value > old:
                beta = next_beta
                break
        else:
            break
        if np.max(abs(step * shift)) < 1e-7:
            break
    score, g, w = objective(x @ beta, m, z)
    rec = dict(
        beta=beta.tolist(),
        center=avg.tolist(),
        sd=sd.tolist(),
        steps=j + 1,
        objective=float(score),
        rows=len(m),
        occupied=int(z.sum()),
        totalExposure=float(m.sum()),
    )
    return rec, x, g, w


def design(raw, center, sd):
    return np.column_stack((np.ones(len(raw)), c.o.previous.standard(raw, center, sd)))


def train(y, history):
    assert list(history) == list(range(2010, y, 2))
    raw, m, z = [np.concatenate(v) for v in zip(*history.values(), strict=True)]
    model, x, g, w = linear(raw, m, z)
    small = [c.old.compressed(x[:, np.array(ix) + 1], w, g, "mark") for ix in GROUPS]
    rules = json.loads(
        subprocess.check_output([c.old.ENGINE], input=json.dumps(small).encode())
    )
    # The archived 'mark' branch supplies the generic information-weighted
    # grouping and residual penalties only. Gradients come from the new objective.
    model.update(
        groups=GROUPS, rules=rules, year=y, trainingBlocks=list(history), task="mark"
    )
    for kind in ("cart", "makoto"):
        model[kind] = c.old.solve(model, x, w, g, kind)
    model["task"] = "neighborhood"
    c.o.SAVE(c.HERE / f"fits/{y}.json", model)
    return model


def response(model, h, code):
    raw = unpack(code, h)
    x = design(raw, model["center"], model["sd"])
    linear = np.clip(x @ model["beta"], -0.85, 0.85)
    effects = [linear]
    for kind in ("cart", "makoto"):
        coeff = model[kind]
        v = c.old.basis(model["rules"], model["groups"], x, kind)
        delta = v @ coeff["alpha"] - x @ coeff["remove"]
        effects.append(linear + np.clip(delta, -0.35, 0.35))
    return np.exp(np.column_stack(effects))


def lookup(model, h, keys, lam):
    k = codes(keys, lam)
    bins = np.flatnonzero(np.bincount(k.ravel()))
    value = response(model, h, bins)
    assert np.all(value > 0)
    table = np.empty((max(bins) + 1, 3))
    table[bins] = value
    return k, table
