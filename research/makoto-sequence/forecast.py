"""Counts of M5+ in the next seven days as negative binomials.

    mean  = usual rate * 7 e^a + K R W(T, T + 7)
    K     = exp(b + s (M - 6) + w . place)
    R     = ((k + seen) / (k + expected so far))^h
    shape = e^r + e^u * seen

W integrates (t + c)^-p. The learners multiply the mean by exp(f(x)).
"""

import json
import subprocess

import numpy as np
from scipy.optimize import minimize
from scipy.special import betainc, digamma, gammaln

import watch as wt
from watch import HOUR, SPAN, ev  # isort: skip
import learners as le  # noqa: E402
import physics as ph  # noqa: E402

LAWS = ("size", "place", "watch", "both")
LEARNERS = ("ridge", "cart", "makoto")
MODELS = LAWS + LEARNERS
INPUTS = (
    "size",
    "time since the main shock",
    "aftershocks expected so far",
    "seen against expected",
    "seen lately",
    "largest so far",
    "what later shocks bring",
    *wt.PLACE,
    "usual rate",
    "past 30 days",
)
AXES = [[0, 1, 2, 3], [3, 4, 5, 6], [0, 7, 10, 13], [1, 3, 7, 13], [2, 3, 14, 15], [8, 9, 11, 12], [1, 5, 6, 15], [4, 7, 10, 14]]
LIMIT = 2.0
START = np.array([0.0, 2.0, np.log(0.02), 1.1, 0.0, -0.5, -1.0, 0.0, 1.0])
WIDTH = np.array([3.0, 1.0, 1.5, 0.2, 1.0, 2.0, 2.0, 2.0, 0.5])
#         b    s    ln c        p    a    r     u     ln k h


def score(y, m, r):
    """Log probability of a count under a mean and a shape."""
    return gammaln(y + r) - gammaln(r) - gammaln(y + 1) + r * np.log(r / (r + m)) + y * np.log(m / (r + m))


def none(m, r, share=1.0):
    """Chance of no event when each counts with some probability."""
    return np.exp(-r * np.log1p(m * share / r))


def below(y, m, r):
    """Chance of a count of y or fewer."""
    return np.where(y < 0, 0.0, betainc(r, np.maximum(y, 0) + 1.0, r / (r + m)))


def scales(place):
    return place.mean(0), np.maximum(place.std(0), 1e-6)


def law(z, r, kind, parts=False):
    b, s, lc, p, a, r0, u, lk, h = z[:9]
    c, k = np.exp(lc), np.exp(lk)
    grow = b + s * (r["m"] - 6)
    if kind in ("place", "both"):
        grow = grow + r["z"] @ z[9:]
    size = np.exp(np.clip(grow, -8, 8))
    ahead = ph.omori(r["issue"] + SPAN, c, p) - ph.omori(r["issue"], c, p)
    known = np.maximum(r["issue"] - HOUR, 0)
    due = size * ph.omori(known, c, p) + r["usual"] * known
    ground = np.exp(a) * r["usual"] * SPAN
    shape, up = np.exp(r0), 1.0
    if kind in ("watch", "both"):
        up = ((k + r["n"]) / (k + due)) ** h
        shape = shape + np.exp(u) * r["n"]
    mean, shape = ground + size * up * ahead, shape * np.ones(len(size))
    return (mean, shape, size, due, up, c, p) if parts else (mean, shape)


def ready(r, m):
    """Rows with standardized place inputs."""
    return r | dict(z=np.clip((r["place"] - np.array(m["mean"])) / np.array(m["sd"]), -4, 4))


def fit_law(r, kind):
    """Penalized likelihood. Place weights get a prior width of a half."""
    more = r["z"].shape[1] if kind in ("place", "both") else 0
    center, width = np.r_[START, np.zeros(more)], np.r_[WIDTH, np.full(more, 0.5)]
    free = np.ones(len(center), bool)
    if kind in ("size", "place"):
        free[6:9] = False

    def loss(v):
        z = center.copy()
        z[free] += v * width[free]
        return -score(r["y"], *law(z, r, kind)).sum() + 0.5 * v @ v

    best = minimize(loss, np.zeros(free.sum()), method="L-BFGS-B", options=dict(maxiter=300, maxfun=20000))
    z = center.copy()
    z[free] += best.x * width[free]
    return z.tolist()


def inputs(r, m):
    """The sixteen inputs of the corrections, from the law that knows place and watches."""
    z = np.array(m["laws"]["both"])
    mean, shape, size, due, up, c, p = law(z, r, "both", parts=True)
    e, n = r["early"], len(size)
    i = e[:, 0].astype(int)
    late = np.bincount(i, e[:, 1] > r["issue"][i] / 4, minlength=n)
    owed = size * up * np.maximum(ph.omori(r["issue"] - HOUR, c, p) - ph.omori(r["issue"] / 4, c, p), 0)
    top = np.full(n, -3.0)
    np.maximum.at(top, i, e[:, 2] - r["m"][i])
    age = r["issue"][i] - e[:, 1]
    bring = np.exp(z[1] * (e[:, 2] - r["m"][i])) * (ph.omori(age + SPAN, c, p) - ph.omori(age, c, p))
    own = ph.omori(r["issue"] + SPAN, c, p) - ph.omori(r["issue"], c, p)
    x = np.column_stack((
        r["m"] - 6,
        np.log(r["issue"] * 24),
        np.log(due + 0.05),
        np.log((r["n"] + 0.5) / (due + 0.5)),
        np.log((late + 0.5) / (owed + 0.5)),
        np.maximum(top, -3),
        np.log1p(np.bincount(i, bring, minlength=n) / own),
        r["place"],
        np.log(r["usual"]),
        np.log1p(r["lately"]),
    ))
    assert x.shape[1] == len(INPUTS) and np.isfinite(x).all()
    return x, mean, shape


def solve(d, y, mean, shape, penalty, start=None):
    """Coefficients of the log multiplier, and one that rescales the shape."""
    ridge = np.r_[1e-6, np.broadcast_to(penalty, d.shape[1] - 1)]
    scale = 1 / np.sqrt((mean / (1 + mean / shape)) @ d**2 + ridge + 1)

    def loss(v):
        b, r = v[:-1] * scale, shape * np.exp(v[-1])
        move = d @ b
        free = np.abs(move) < LIMIT
        m = mean * np.exp(np.clip(move, -LIMIT, LIMIT))
        value = -score(y, m, r).sum() + 0.5 * ridge @ b**2 + 0.5 * v[-1] ** 2
        slope = -d.T @ (free * (y - m) * r / (r + m)) + ridge * b
        last = -(r * (digamma(y + r) - digamma(r) + np.log(r / (r + m)) + 1 - (y + r) / (r + m))).sum()
        return value, np.r_[slope * scale, last + v[-1]]

    first = np.zeros(d.shape[1] + 1) if start is None else np.r_[start[:-1] / scale, start[-1]]
    best = minimize(loss, first, jac=True, method="L-BFGS-B", options=dict(maxiter=500, ftol=1e-10))
    return np.r_[best.x[:-1] * scale, best.x[-1]]


def line(x, m):
    return np.column_stack((np.ones(len(x)), le.standard(x, m["x"])))


def extras(d, m, kind):
    v, t = le.basis(m["rules"], AXES, d, kind), m[kind]
    return (v - np.array(t["mean"])) / np.array(t["sd"])


def fit_laws(r):
    mean, sd = scales(r["place"])
    m = dict(mean=mean.tolist(), sd=sd.tolist())
    r = ready(r, m)
    m["laws"] = {k: fit_law(r, k) for k in LAWS}
    # Share of M5+ that reach M6, for the chance of a larger one.
    m["six"] = float((r["y6"].sum() + 1) / (r["y"].sum() + 10))
    return m


def fit_learners(r, m, ridge, folds):
    """Adds corrections. folds maps cart and makoto to penalties, or is empty."""
    r = ready(r, m)
    x, mean, shape = inputs(r, m)
    m = m | dict(x=dict(mean=x.mean(0).tolist(), sd=np.maximum(x.std(0), 1e-6).tolist()))
    d, y = line(x, m), r["y"]
    b = solve(d, y, mean, shape, ridge)
    m["ridge"] = dict(beta=b.tolist())
    if not folds:
        return m
    now, wide = mean * np.exp(np.clip(d @ b[:-1], -LIMIT, LIMIT)), shape * np.exp(b[-1])
    weight = now / (1 + now / wide)
    left = (y - now) / (1 + now / wide)
    wire = json.dumps([le.compressed(d[:, 1:][:, ax], weight, left, "mark") for ax in AXES], allow_nan=False)
    m["rules"] = json.loads(subprocess.check_output([le.ENGINE], input=wire.encode()))
    for kind, penalty in folds.items():
        v = le.basis(m["rules"], AXES, d, kind)
        at = weight @ v / weight.sum()
        sd = np.sqrt(weight @ (v - at) ** 2 / weight.sum())
        m[kind] = dict(mean=at.tolist(), sd=np.where(sd > 1e-3, sd, 1e300).tolist(), terms=v.shape[1])
        each = np.r_[np.full(d.shape[1] - 1, ridge), np.full(v.shape[1], penalty)]
        warm = np.r_[b[:-1], np.zeros(v.shape[1]), b[-1]]
        m[kind]["beta"] = solve(np.column_stack((d, extras(d, m, kind))), y, mean, shape, each, warm).tolist()
    return m


def predict(r, m, kinds=MODELS):
    """Mean and shape of the count for each kind of model."""
    r, out = ready(r, m), {}
    x, mean, shape = inputs(r, m)
    for kind in kinds:
        if kind in LAWS:
            out[kind] = law(np.array(m["laws"][kind]), r, kind)
            continue
        d, b = line(x, m), np.array(m[kind]["beta"])
        if kind != "ridge":
            d = np.column_stack((d, extras(d, m, kind)))
        out[kind] = mean * np.exp(np.clip(d @ b[:-1], -LIMIT, LIMIT)), shape * np.exp(b[-1])
    return {k: np.column_stack(v) for k, v in out.items()}
