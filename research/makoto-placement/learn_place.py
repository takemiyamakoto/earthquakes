"""Fit conditional location probabilities. No outcome is read in predict()."""

import json
import subprocess
import numpy as np

from allocation import groups, join, training_path, K, NAMES
from origins import t, HERE, DAYS, OUT, save

ENGINE = HERE / "search/target/release/placement-search"
METHODS = ("ridge", "cart", "makoto", "isotropic", "noSmall", "rotated")
AXES = (
    (0, 1, 2, 3),
    (1, 2, 4, 5),
    (0, 6, 7, 12),
    (1, 4, 8, 9),
    (3, 6, 10, 13),
    (1, 5, 7, 10),
    (0, 3, 8, 11),
    (6, 7, 9, 11),
)
MODELS = ("full", "isotropic", "noSmall")


def intervals(r):
    start = groups(r)
    return start, np.diff(np.r_[start, len(r)])


def scale(r, values):
    if not len(r):
        return np.empty_like(values)
    start, size = intervals(r)
    m = r["mean"]
    parts = m[:, None] * np.exp(values)
    denominator = np.add.reduceat(parts, start, axis=0)
    ratios = np.add.reduceat(m, start)[:, None] / denominator
    return parts * np.repeat(ratios, size, axis=0)


def centered(x, w, segments):
    start, size = segments
    mean = (
        np.add.reduceat(x * w[:, None], start, axis=0)
        / np.add.reduceat(w, start)[:, None]
    )
    return x - np.repeat(mean, size, axis=0)


def train_rows(y):
    blocks = []
    for b in range(2012, y, 2):
        for h in DAYS:
            if t.a.ledger(h, b)[-1]["ends"] > t.a.daynum(y):
                raise ValueError("Overlap")
            blocks.append(np.load(training_path(h, b)))
    return join(blocks)


def fit_linear(r, x):
    segments = intervals(r)
    start, size = segments
    count = r["n"].astype(float) / 6
    totals = np.add.reduceat(count, start)
    m = r["mean"]
    log0 = np.log(np.add.reduceat(m, start))

    def objective(beta):
        eta = np.clip(x @ beta, -8, 8)
        moved = m * np.exp(eta)
        sums = np.add.reduceat(moved, start)
        weights = moved * np.repeat(totals / sums, size)
        value = (
            count @ eta - totals @ (np.log(sums) - log0) - 0.5 * beta @ (penalty * beta)
        )
        return value, weights

    beta = np.zeros(K)
    penalty = np.zeros(K)
    _, w = objective(beta)
    u = centered(x, w, segments)
    penalty = 55.0 + 170.0 * (w @ (u**2)) / w.sum()
    for k in range(16):
        value, w = objective(beta)
        u = centered(x, w, segments)
        cov = u.T @ (w[:, None] * u) + np.diag(penalty)
        step = np.linalg.solve(cov, x.T @ (count - w) - penalty * beta)
        if np.max(np.abs(step)) < 1e-7:
            break
        for j in range(12):
            next_beta = beta + step * 2 ** (-j)
            if objective(next_beta)[0] > value:
                beta = next_beta
                break
        else:
            break
    value, w = objective(beta)
    return dict(beta=beta.tolist(), objective=float(value), steps=k + 1), w, count - w


def batch_rules(x, axes, w, g):
    batches = [t.activity.compressed(x[:, idx], w, g, "mark") for idx in axes]
    wire = json.dumps(batches, allow_nan=False).encode()
    return json.loads(subprocess.check_output([ENGINE], input=wire))


def basis(x, unit, kind):
    return t.activity.basis(
        unit["rules"], unit["axes"], np.column_stack((np.ones(len(x)), x)), kind
    )


def new_terms(r, x, w, g, unit, kind):
    # The projection is conditional on the same groups as the multinomial model.
    seg = intervals(r)
    u = centered(x, w, seg)
    z = centered(basis(x, unit, kind), w, seg)
    remove = np.linalg.solve(
        u.T @ (w[:, None] * u) + np.eye(K) * 1e-6, u.T @ (w[:, None] * z)
    )
    z -= u @ remove
    gram = z.T @ (w[:, None] * z)
    penalty = (22 + 550 * gram.diagonal() / w.sum()) * (3 if kind == "makoto" else 1)
    alpha = np.linalg.solve(gram + np.diag(penalty), z.T @ g)
    return dict(alpha=alpha.tolist(), remove=(remove @ alpha).tolist())


def fit_unit(r, omit):
    x = r["x"].astype(float) / 8
    if omit is not None:
        x[:, omit] = 0
    axes = [list(g) for g in AXES if omit not in g]
    unit, w, g = fit_linear(r, x)
    unit.update(axes=axes, omit=omit, rules=batch_rules(x, axes, w, g))
    for method in ["cart", "makoto"] if omit is None else ["makoto"]:
        unit[method] = new_terms(r, x, w, g, unit, method)
    return unit


def modelpath(y):
    return OUT / f"fits/{y}.json"


def fit(y):
    if y not in range(2014, 2027, 2):
        raise ValueError(y)
    r = train_rows(y)
    model = dict(
        year=y,
        through=y - 1,
        fields=NAMES,
        groups=len(groups(r)),
        events=int(r["n"].sum()),
        cells=len(r),
    )
    for key, omit in zip(MODELS, (None, 10, 11), strict=True):
        model[key] = fit_unit(r, omit)
    save(modelpath(y), model)
    print("fit", y, len(r), model["events"], flush=True)


def terms(x, unit, kind):
    if kind == "ridge":
        return np.zeros(len(x))
    coef = unit[kind]
    return basis(x, unit, kind) @ coef["alpha"] - x @ coef["remove"]


def logmoves(model, values):
    result = []
    for name in METHODS:
        part = "full" if name not in ("isotropic", "noSmall") else name
        kind = name if name in ("cart", "ridge") else "makoto"
        fit = model[part]
        x = values.astype(float) / 8
        if fit["omit"] is not None:
            x[:, fit["omit"]] = 0
        if name == "rotated":
            x[:, 10] *= -1
        linear = (x @ fit["beta"]).clip(-0.7, 0.7)
        v = terms(x, fit, kind)
        result.append((0.80 * linear + 0.55 * v.clip(-0.5, 0.5)).clip(-0.72, 0.72))
    return np.column_stack(result)


def predict(model, r):
    if not len(r):
        return np.empty((0, len(METHODS)))
    return scale(r, logmoves(model, r["x"]))


if __name__ == "__main__":
    fit(2014)
