"""Joint Makoto basis fits for counts and the conditional first-event mark."""

from time import monotonic
import json
import subprocess
import sys
import numpy as np
from scipy.special import expit, logit

import history as hist
from observations import (
    a,
    c,
    DAYS,
    N,
    CACHE,
    HERE,
    OUT,
    LOCK,
    READ,
    SAVE,
    SHAPE,
    WEIGHT,
    previous,
    pool,
    years,
    mark_inputs,
)

ENGINE = HERE / "search/target/release/marks"
MARKS = [(0, 1, 2, 3), (0, 2, 6, 7), (1, 2, 4, 5), (0, 1, 3, 8), (2, 3, 5, 8)]
TASKS = ("state", "shared", "mark")
FAMILIES = ("ridge", "cart", "makoto")
ORIGIN = float(logit(0.92))


def training(y, task):
    if y >= 2014 and not LOCK.exists():
        raise ValueError("Missing choice")
    xx, mm, yy = [], [], []
    for b in range(2008, y, 2):
        assert all(a.ledger(h, b)[-1]["ends"] <= a.daynum(y) for h in DAYS)
        total = np.zeros((2, N, 2))
        for h in DAYS:
            with np.load(CACHE / f"cases-{b}-{h}.npz") as r:
                if task == "mark":
                    code, mean, count, interval = r["marks"].T
                    assert np.all(interval == h) and np.all(count >= 1)
                    xx.append(mark_inputs(code.astype(int), h))
                    mm.append(-np.expm1(-mean) / mean)
                    yy.append(count)
                else:
                    total += r["totals"] * WEIGHT
        if task != "mark":
            x = hist.load(b)
            if task == "shared":
                total = total.sum(axis=0, keepdims=True)
            for i, (m, n) in enumerate(total.transpose(0, 2, 1)):
                assert np.all(m[n > 0] > 0)
                eligible = m > 0
                xx.append(np.column_stack((x[eligible], np.full(eligible.sum(), i))))
                mm.append(m[eligible])
                yy.append(n[eligible])
    return np.vstack(xx), np.concatenate(mm), np.concatenate(yy)


def mark_loss(eta, m, y):
    q = expit(ORIGIN + eta)
    p = m * q
    # Conditional on y, exactly one event carries a first mark.
    value = np.sum(np.log(p) + (y - 1) * np.log1p(-p)) * WEIGHT
    gradient = (1 - y * p) * (1 - q) / (1 - p) * WEIGHT
    info = y * p * (1 - q) ** 2 / (1 - p) * WEIGHT
    return value, gradient, info


def mark_linear(raw, m, y):
    total = y.sum()
    center = y @ raw / total
    sd = np.sqrt(np.maximum(y @ (raw * raw) / total - center**2, 1e-4))
    x = np.column_stack((np.ones(len(y)), previous.standard(raw, center, sd)))
    penalty = np.full(x.shape[1], 35.0)
    penalty[0] = 10
    beta = np.zeros(x.shape[1])
    for iteration in range(18):
        value, g, w = mark_loss(x @ beta, m, y)
        direction = np.linalg.solve(
            x.T @ (w[:, None] * x) + np.diag(penalty), g @ x - penalty * beta
        )
        for step in 2.0 ** (-np.arange(10)):
            prop = beta + step * direction
            v = mark_loss(x @ prop, m, y)[0]
            if (
                v - 0.5 * (prop * penalty) @ prop
                > value - 0.5 * (beta * penalty) @ beta
            ):
                beta = prop
                break
        else:
            break
        if np.max(abs(step * direction)) < 1.0e-7:
            break
    value, g, w = mark_loss(x @ beta, m, y)
    return (
        x,
        g,
        w,
        dict(
            center=center.tolist(),
            sd=sd.tolist(),
            beta=beta.tolist(),
            objective=float(value),
            steps=iteration + 1,
        ),
    )


def compressed(z, w, g, task):
    if task != "mark":
        return previous.grouped(z, w, g + w)
    code = previous.morton(z, w)
    ix = np.argsort(code, kind="stable")
    starts = np.r_[0, 1 + np.flatnonzero(np.diff(code[ix]))]

    def accum(a):
        return np.r_[0.0, np.cumsum(np.add.reduceat(a[ix], starts))]

    mass = accum(w)
    edges = np.linspace(0, mass[-1], 257)

    def split(a):
        return np.diff(np.interp(edges, mass, accum(a)))

    info = np.diff(edges)
    assert np.isclose(split(g).sum(), g.sum()) and min(info) > 0
    return np.column_stack(
        [
            *[np.clip(split(w * v) / info, -4.0, 4.0) for v in z.T],
            np.clip(split(g) / (info + 1.0), -2.0, 2.0),
        ]
    ).tolist()


def basis(rules, groups, x, kind):
    values = []
    for indices, search in zip(groups, rules, strict=True):
        cols = [x[:, j + 1] for j in indices]
        for name in ("cart",) if kind == "cart" else ("relu", "deep", "geometry"):
            block = search[name]
            if "units" in block:
                terms = list(cols)
                for unit in block["units"]:
                    v = np.maximum(0, c.oldfit.form(unit, terms))
                    terms.append(v)
                    values.append(v)
            else:
                values.extend(c.oldfit.features(block, cols))
    return np.column_stack(values) if values else np.zeros((len(x), 0))


def solve(record, x, w, g, kind):
    gram = None
    for i in range(0, len(w), 24576):
        sl = slice(i, i + 24576)
        u = np.column_stack(
            (x[sl], basis(record["rules"], record["groups"], x[sl], kind))
        )
        if gram is None:
            gram = np.zeros((u.shape[1], u.shape[1]))
            score = np.zeros(len(gram))
        gram += u.T @ (u * w[sl, None])
        score += g[sl] @ u
    n = x.shape[1]
    project = np.linalg.solve(gram[:n, :n] + np.eye(n) * 1e-6, gram[:n, n:])
    cov = gram[n:, n:] - gram[n:, :n] @ project
    cov = (cov + cov.T) * 0.5
    strength = 3 if kind == "makoto" else 1
    base, scale = (2.0, 160.0) if record["task"] == "mark" else (30.0, 3200.0)
    diag = strength * (base + scale * np.maximum(cov.diagonal(), 0) / w.sum())
    alpha = np.linalg.solve(cov + np.diag(diag), score[n:] - score[:n] @ project)
    return dict(alpha=alpha.tolist(), remove=(project @ alpha).tolist())


def fit(y, task):
    raw, m, n = training(y, task)
    if task == "mark":
        x, g, w, r = mark_linear(raw, m, n)
        groups = MARKS
    else:
        x, w, r = previous.linear(raw, m, n)
        g = n - w
        groups = hist.GROUPS
    del raw
    data = [compressed(x[:, np.array(axes) + 1], w, g, task) for axes in groups]
    rules = json.loads(
        subprocess.check_output([ENGINE], input=json.dumps(data).encode())
    )
    r.update(year=y, task=task, through=y - 1, rows=len(n), groups=groups, rules=rules)
    for kind in ("cart", "makoto"):
        r[kind] = solve(r, x, w, g, kind)
    return r


def model(y, key):
    record = READ(OUT / f"fits/{y}-{key}.json")
    if record["task"] != key or record["year"] != y or record["through"] != y - 1:
        raise ValueError("Wrong model")
    return record


def apply(record, raw):
    x = np.column_stack(
        (np.ones(len(raw)), previous.standard(raw, record["center"], record["sd"]))
    )
    is_mark = record["task"] == "mark"
    linear = x @ record["beta"]
    if not is_mark:
        linear = np.clip(linear, -0.6, 0.6)
    limit = 0.8 if is_mark else 0.32
    outputs = [linear]
    for kind in ("cart", "makoto"):
        a = record[kind]
        change = (
            basis(record["rules"], record["groups"], x, kind) @ a["alpha"]
            - x @ a["remove"]
        )
        outputs.append(linear + np.clip(change, -limit, limit))
    z = np.column_stack(outputs)
    return (
        expit(ORIGIN + np.clip(z, -4, 4)) if is_mark else np.clip(0.65 * z, -0.47, 0.47)
    )


def tables(y, h):
    raw = hist.load(y)
    state = model(y, "state")
    shared = model(y, "shared")

    def features(i):
        return np.column_stack((raw, np.full(N, i)))

    rates = np.column_stack(
        (
            apply(state, features(0)),
            apply(state, features(1)),
            apply(shared, features(0))[:, 2],
        )
    )
    marks = apply(model(y, "mark"), mark_inputs(np.arange(np.prod(SHAPE)), h))
    return np.ascontiguousarray(rates), np.ascontiguousarray(marks)


def run(key):
    y, task = key
    start = monotonic()
    record = fit(y, task)
    SAVE(OUT / f"fits/{y}-{task}.json", record)
    print(
        y,
        task,
        record["rows"],
        len(record["makoto"]["alpha"]),
        round(monotonic() - start, 1),
        flush=True,
    )


if __name__ == "__main__":
    pool(run, [(y, t) for y in years(sys.argv[1]) for t in TASKS])
