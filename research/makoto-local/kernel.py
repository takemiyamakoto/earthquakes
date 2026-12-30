"""Regularized rate fit centered on an additive M3 intensity with learned departures."""

import json
import subprocess
import numpy as np
from localdata import (
    a,
    o,
    OUT,
    CHOICE,
    HERE,
    TMP,
    DAYS,
    READ,
    SAVE,
    decode,
    prior,
    collapse,
)

GROUPS = ((0, 1, 6, 7), (0, 2, 3, 4), (1, 2, 4, 5), (0, 1, 3, 5), (0, 2, 5, 6))
ENGINE = HERE / "search/target/release/local-search"


def training(y):
    tables = []
    if y >= 2014 and not CHOICE.exists():
        raise ValueError("not locked")
    for b in range(2008, y, 2):
        for h in DAYS:
            if a.ledger(h, b)[-1]["ends"] > a.daynum(y):
                raise ValueError("overlap")
            with np.load(TMP / f"fit-{h}-{b}.npz") as f:
                tables.append(dict(f))
    z = collapse(*(np.concatenate([r[k] for r in tables]) for k in ("key", "m", "n")))
    return decode(z["key"]), z["m"] / 6, z["n"] / 6


def linear(x, m, n, short=False):
    # Keep the M3 kernel coordinate in log units, preserving large rate contrasts.
    center = m @ x / m.sum()
    sd = np.sqrt(np.maximum(m @ (x * x) / m.sum() - center**2, 0.25))
    center[0], sd[0] = 0, 2
    z = o.previous.standard(x, center, sd)
    x = np.column_stack((np.ones(len(n)), z))
    penalty = np.full(x.shape[1], 100.0)
    penalty[0] = 140.0
    start = np.zeros(x.shape[1])
    if short:
        x[:, [1, 3, 4, 5, 6]] = 0
    else:
        start[1] = 1.5
        penalty[1] = 12.0
    beta = start.copy()

    def value(beta):
        pred = np.clip(x @ beta, -1, 5)
        return (
            n @ pred
            - m @ np.expm1(pred)
            - 0.5 * ((beta - start) * penalty) @ (beta - start)
        )

    for k in range(24):
        w = m * np.exp(np.clip(x @ beta, -1, 5))
        g = x.T @ (n - w) - penalty * (beta - start)
        step = np.linalg.solve(x.T @ (w[:, None] * x) + np.diag(penalty), g)
        current = value(beta)
        for i in range(14):
            b = beta + step * (0.5**i)
            if value(b) > current:
                beta = b
                break
        else:
            break
        if max(abs(step)) < 1.0e-7:
            break
    w = m * np.exp(np.clip(x @ beta, -1, 5))
    return (
        x,
        w,
        dict(
            beta=beta.tolist(),
            center=center.tolist(),
            sd=sd.tolist(),
            steps=k + 1,
            objective=float(value(beta)),
        ),
    )


def fit(y):
    raw, m, n = training(y)
    _, _, masked = linear(raw, m, n, True)
    x, w, model = linear(raw, m, n)
    # Small exposures warrant less attenuation of the search response than a full grid.
    batches = [
        prior.compressed(x[:, np.asarray(ids) + 1], w, n - w, "mark") for ids in GROUPS
    ]
    rules = json.loads(
        subprocess.check_output([ENGINE], input=json.dumps(batches).encode())
    )
    model.update(task="mark", groups=GROUPS, rules=rules)
    for method in ("cart", "makoto"):
        model[method] = prior.solve(model, x, w, n - w, method)
    model.update(
        task="local",
        year=y,
        rows=len(w),
        expected=float(m.sum()),
        events=float(n.sum()),
        masked=masked,
    )
    SAVE(OUT / f"fits/{y}.json", model)
    print("model", y, len(n), round(n.sum(), 1), np.round(model["beta"], 3), flush=True)


def model(y):
    rec = READ(OUT / f"fits/{y}.json")
    if rec["year"] != y or rec["task"] != "local":
        raise ValueError("model vintage")
    return rec


def predict(record, code):
    raw = decode(code)
    x = np.column_stack(
        (np.ones(len(code)), o.previous.standard(raw, record["center"], record["sd"]))
    )
    masked = x @ record["masked"]["beta"]
    linear = np.clip(x @ record["beta"], -1, 5)
    output = [masked, linear]
    for kind in ("cart", "makoto"):
        residual = (
            prior.basis(record["rules"], record["groups"], x, kind)
            @ record[kind]["alpha"]
            - x @ record[kind]["remove"]
        )
        output.append(linear + np.clip(residual, -0.8, 0.8))
    return np.clip(np.column_stack(output), -0.7, 4.5)
