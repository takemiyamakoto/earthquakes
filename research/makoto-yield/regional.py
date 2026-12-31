"""A yield for every report, fitted by the likelihood of the hourly forecast.

    rate = e^level * midnight part + sum_j e^g(x_j) * r_j

r_j is what report j adds under the eighth study's single law, whose parameters
stay fixed. Makoto proposes hinges and folds in four inputs at a time, CART splits
the same searches, and the event likelihood sets every weight at once.
"""

import json
import subprocess
from functools import cache

import numpy as np
from scipy.optimize import minimize
from scipy.sparse import csr_array

import places as pl
from places import NAMES, OUT, ev  # isort: skip
import hourly  # noqa: E402
import learners as le  # noqa: E402
import physics as ph  # noqa: E402

KINDS = ("depth", "ridge", "cart", "makoto")
AXES = [[0, 1, 4, 6], [0, 5, 6, 7], [1, 2, 3, 6], [3, 4, 6, 7], [0, 2, 3, 7], [1, 4, 5, 7]]
PENALTIES = dict.fromkeys(("depth", "ridge"), (10.0, 30.0, 100.0, 300.0))
PENALTIES |= dict.fromkeys(("cart", "makoto"), (100.0, 300.0, 1000.0, 3000.0))
LIMIT = 2.0
LEVEL = 0.3
START = 2000


@cache
def links(y, mode):
    b = ev.block(y)
    keep = ("event", "base", "total", "hours", "e_hour", f"{mode}_trig")
    return {k: b[k] for k in keep}, ph.causes(b, mode), b["region"].sum()


def pieces(y, mode, fit, old=False):
    """Midnight rate at events, each report's share of it, and expected counts."""
    b, (e, i, box, bin0), region = links(y, mode)
    v = np.array(fit["v"])
    c, p, t = np.exp(v[2]), v[3], b[f"{mode}_trig"]
    size, s2 = ph.yields(t[:, 4], v), ph.scale2(t[:, 4], v)
    r = size[i] * ev.mass(box, s2[i]) * (ph.omori(bin0 + 1 / ev.HOURS, c, p) - ph.omori(bin0, c, p))
    a0, a1 = ph.left(t)
    inside = 1 - np.sqrt(s2 / (s2 + ev.reach(t[:, 4]) ** 2))
    x, aged = pl.load(y, mode)
    if old:
        x = np.column_stack((x[:, :6], aged))
    return dict(
        still=np.exp(v[7]) * hourly.midnight(b, fit["eta"]),
        e=e,
        j=i,
        r=r,
        due=size * inside * (ph.omori(a1, c, p) - ph.omori(a0, c, p)),
        x=x,
        base=np.exp(v[7]) * region,
    )


def gather(years, mode, fit, old=False):
    parts = [pieces(y, mode, fit, old) for y in years]
    ne = np.cumsum([0] + [len(q["still"]) for q in parts])
    nj = np.cumsum([0] + [len(q["due"]) for q in parts])
    out = {k: np.concatenate([q[k] for q in parts]) for k in ("still", "r", "due", "x")}
    e = np.concatenate([q["e"] + a for q, a in zip(parts, ne)])
    j = np.concatenate([q["j"] + a for q, a in zip(parts, nj)])
    out["r"] = csr_array((out["r"], (e, j)), shape=(ne[-1], nj[-1]))
    return out | dict(base=sum(q["base"] for q in parts), level=fit["v"][7])


def solve(d, g, penalty, start=None):
    """Level and coefficients. The first column of d is the intercept."""
    ridge = np.r_[1e-6, np.broadcast_to(penalty, d.shape[1] - 1)]
    scale = 1 / np.sqrt(g["due"] @ d**2 + ridge + 1)
    flip = g["r"].T.tocsr()

    def loss(z):
        level, b = z[0], z[1:] * scale
        move = d @ b
        free = np.abs(move) < LIMIT
        up = np.exp(np.clip(move, -LIMIT, LIMIT))
        still = np.exp(level) * g["still"]
        full = still + g["r"] @ up
        part = 1 / full
        due = g["due"] * up
        value = -np.log(full).sum() + np.exp(level) * g["base"] + due.sum()
        value += 0.5 * ridge @ b**2 + 0.5 * ((g["level"] + level) / LEVEL) ** 2
        slope = d.T @ (free * (due - up * (flip @ part))) + ridge * b
        first = np.exp(level) * g["base"] - still @ part + (g["level"] + level) / LEVEL**2
        return value, np.r_[first, slope * scale]

    z0 = np.zeros(d.shape[1] + 1) if start is None else np.r_[start[0], start[1:] / scale]
    best = minimize(loss, z0, jac=True, method="L-BFGS-B", options=dict(maxiter=500, maxfun=600, ftol=1e-10))
    return np.r_[best.x[0], best.x[1:] * scale], best


def design(m, x):
    z = le.standard(x, m)
    z[:, m["drop"]] = 0
    return np.column_stack((np.ones(len(z)), z))


def extras(m, line, kind):
    v = le.basis(m["rules"], AXES, line, kind)
    t = m[kind]
    return (v - np.array(t["mean"])) / np.array(t["sd"])


def train(y, mode, penalty, kinds=KINDS, drop=(), old=False, shuffle=None):
    """Fit to blocks before y. Lines take the penalty of ridge in every kind but depth."""
    fit = ph.model(y, mode)
    g = gather(range(START, y, 2), mode, fit, old)
    if shuffle is not None:
        g["x"][:, 1:] = g["x"][np.random.default_rng(shuffle).permutation(len(g["x"])), 1:]
    return learn(g, penalty, kinds, drop) | dict(year=y, mode=mode, old=old)


def learn(g, penalty, kinds=KINDS, drop=()):
    w = g["due"]
    mean = w @ g["x"] / w.sum()
    sd = np.sqrt(w @ (g["x"] - mean) ** 2 / w.sum())
    m = dict(mean=mean.tolist(), sd=np.maximum(sd, 1e-6).tolist(), drop=list(drop))
    line = design(m, g["x"])
    if "depth" in kinds:
        m["depth"] = dict(beta=solve(line[:, [0, 1, 2, 3]], g, penalty["depth"])[0].tolist())
    b, _ = solve(line, g, penalty["ridge"])
    m["ridge"] = dict(beta=b.tolist())
    trees = [k for k in kinds if k in ("cart", "makoto")]
    if not trees:
        return m
    # One set of searches for both, on what the straight lines leave.
    up = np.exp(np.clip(line @ b[1:], -LIMIT, LIMIT))
    mu = w * up
    seen = up * (g["r"].T @ (1 / (np.exp(b[0]) * g["still"] + g["r"] @ up)))
    wire = json.dumps([le.compressed(line[:, 1:][:, ax], mu, seen - mu, "mark") for ax in AXES], allow_nan=False)
    m["rules"] = json.loads(subprocess.check_output([le.ENGINE], input=wire.encode()))
    for kind in trees:
        v = le.basis(m["rules"], AXES, line, kind)
        at = mu @ v / mu.sum()
        s = np.sqrt(mu @ (v - at) ** 2 / mu.sum())
        m[kind] = dict(mean=at.tolist(), sd=np.where(s > 1e-3, s, 1e300).tolist(), terms=v.shape[1])
        d = np.column_stack((line, extras(m, line, kind)))
        each = np.r_[np.full(line.shape[1] - 1, penalty["ridge"]), np.full(v.shape[1], penalty[kind])]
        m[kind]["beta"] = solve(d, g, each, np.r_[b, np.zeros(v.shape[1])])[0].tolist()
    return m


def yields(m, x, kind):
    """Level and the log yield of each report over the single law."""
    line = design(m, x)
    b = np.array(m[kind]["beta"])
    if kind == "depth":
        line = line[:, :4]
    elif kind != "ridge":
        line = np.column_stack((line, extras(m, line, kind)))
    return b[0], np.clip(line @ b[1:], -LIMIT, LIMIT)


def fitpath(y, mode):
    return OUT / f"fits/{mode}-{y}.json"


def choice():
    return json.loads((OUT / "develop.json").read_text())["choice"]


def save(y, mode):
    m = train(y, mode, choice()[mode])
    fitpath(y, mode).parent.mkdir(parents=True, exist_ok=True)
    fitpath(y, mode).write_text(json.dumps(m) + "\n")
    return m


@cache
def saved(y, mode):
    return json.loads(fitpath(y, mode).read_text())


def describe(m, kind):
    b = np.array(m[kind]["beta"])
    return dict(level=b[0], base=b[1]) | dict(zip(NAMES, b[2:10]))
