"""Ridge, CART and Makoto Learn corrections on the same rows and penalties.

Makoto proposes hinges and folds over four inputs at a time. CART splits the
same searches. The count likelihood then fits every coefficient at once.
"""

import json
import subprocess
import sys

import numpy as np

import events as ev
import physics as ph
import rows
from events import MODES, OUT, ROOT
from fit import basis, compressed

ENGINE = ROOT / "research/makoto-placement/search/target/release/placement-search"
ENGINE_SHA = "ae57a170e87e9219e787d5e1a92516e27d4fde1b94d56fade75ac5abb92ddac0"
AXES = [
    [0, 2, 3, 4],
    [0, 3, 6, 7],
    [1, 2, 6, 11],
    [2, 3, 5, 6],
    [0, 4, 8, 9],
    [2, 6, 10, 11],
    [1, 5, 8, 11],
    [0, 1, 3, 7],
]
KINDS = ("ridge", "cart", "makoto")
CAP = 1.0
PENALTY = 25.0


def standard(x, model):
    z = (x - np.array(model["mean"])) / np.array(model["sd"])
    return np.clip(z, -4, 4)


def newton(d, rate, n, penalty):
    """Poisson coefficients with the physics as offset."""
    beta = np.zeros(d.shape[1])

    def value(b):
        eta = np.clip(d @ b, -5, 5)
        return n @ eta - rate @ np.exp(eta) - 0.5 * penalty @ b**2

    now = value(beta)
    for _ in range(40):
        w = rate * np.exp(np.clip(d @ beta, -5, 5))
        g = d.T @ (n - w) - penalty * beta
        step = np.linalg.solve(d.T @ (w[:, None] * d) + np.diag(penalty), g)
        for j in range(20):
            new = value(beta + step * 0.5**j)
            if new >= now:
                break
        else:
            break
        beta, gain, now = beta + step * 0.5**j, new - now, new
        if gain < 1e-7:
            break
    return beta


def extras(z, model, kind):
    full = np.column_stack((np.ones(len(z)), z))
    v = basis(model["rules"], model["axes"], full, kind)
    t = model[kind]
    return (v - np.array(t["mean"])) / np.array(t["sd"])


def train(y, mode, first=ph.FIRST_FIT):
    parts = [rows.sample(rows.load(b, mode)) for b in range(first, y, 2)]
    r = {k: np.concatenate([q[k] for q in parts]) for k in ("x", "rate", "n")}
    rate, n = r["rate"], r["n"]
    mean = rate @ r["x"] / rate.sum()
    sd = np.sqrt(rate @ (r["x"] - mean) ** 2 / rate.sum())
    m = dict(year=y, mode=mode, rows=len(n), events=int(n.sum()), mean=mean.tolist(), sd=sd.tolist(), axes=AXES)
    z = standard(r["x"], m)
    line = np.column_stack((np.ones(len(z)), z))
    flat = np.r_[1e-6, np.full(z.shape[1], PENALTY)]
    beta = newton(line, rate, n, flat)
    m["ridge"] = dict(beta=beta.tolist())
    w = rate * np.exp(np.clip(line @ beta, -5, 5))
    wire = json.dumps([compressed(z[:, ax], w, n - w, "mark") for ax in AXES], allow_nan=False)
    m["rules"] = json.loads(subprocess.check_output([ENGINE], input=wire.encode()))
    for kind in KINDS[1:]:
        v = basis(m["rules"], AXES, line, kind)
        mu = w @ v / w.sum()
        s = np.sqrt(w @ (v - mu) ** 2 / w.sum())
        m[kind] = dict(mean=mu.tolist(), sd=np.where(s > 1e-3, s, np.inf).tolist())
        d = np.column_stack((line, extras(z, m, kind)))
        b = newton(d, rate, n, np.r_[flat, np.full(v.shape[1], PENALTY)])
        m[kind].update(beta=b.tolist(), terms=v.shape[1], sd=np.where(s > 1e-3, s, 1e300).tolist())
    return m


def moves(m, x):
    """Log changes before strength and cap, one column for each learner."""
    z = standard(x, m)
    line = np.column_stack((np.ones(len(z)), z))
    out = [line @ m["ridge"]["beta"]]
    for kind in KINDS[1:]:
        out.append(np.column_stack((line, extras(z, m, kind))) @ m[kind]["beta"])
    return np.column_stack(out)


def factor(move, strength):
    return np.exp(np.clip(strength * move, -CAP, CAP))


def modelpath(y, mode):
    return OUT / f"fits/{mode}-{y}.json"


def fit(y, mode):
    m = train(y, mode)
    path = modelpath(y, mode)
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(m) + "\n")
    print("fit", y, mode, m["rows"], m["events"], {k: m[k]["terms"] for k in KINDS[1:]}, flush=True)


if __name__ == "__main__":
    for mode in MODES:
        fit(int(sys.argv[1]), mode)
