"""Compute changes on affected cells. Retain exact all-cell ledgers elsewhere."""

import numpy as np
from time import monotonic
from localdata import (
    o,
    a,
    scored,
    CHOICE,
    TMP,
    OUT,
    N,
    baseline,
    old_layers,
    tape,
    window,
    encode,
)
import kernel

REF = (0, 1, 2, 5, 6, 7, 9, 10, 11)
ORIGINAL = tuple(scored.NAMES[i].replace("half", "state") for i in REF)
BASE = ORIGINAL.index("oldMakoto")
METHODS = ("Mask", "Ridge", "Cart", "Makoto", "Shift", "Transfer")
OPTIONS = {"half": 0.5, "full": 1.0}
NAMES = ORIGINAL + tuple(s + m for s in OPTIONS for m in METHODS)
P = len(REF)
K = len(NAMES)
EDGES = np.array([1e-6, 1e-5, 1e-4, 0.001, 0.01, 0.05, 0.1, 0.25, 0.5])


def path(h, y):
    return TMP / f"new-{h}-{y}.npz"


def logvoid(soon, t, s, h, layers, ix):
    ratio, sources, theta = layers
    mu = soon[ix] * o.c.factor(sources[s], t)[ix]
    q, alpha, k = theta[s]
    v = -q * mu if h == 30 else -np.log1p(k * alpha * mu) / k
    return v + np.log1p(np.expm1(v) * (ratio[ix, 2] - 1))


def fill(m, ix, keep=6520):
    u = m.copy()
    u[ix] = -1.0
    if len(m) - len(ix) <= keep:
        return np.setdiff1d(np.arange(len(m)), ix)
    return winners(u, np.arange(len(u)), keep)


def winners(rates, indices, keep=6520):
    rank = len(rates) - keep
    edge = np.partition(rates, rank)[rank]
    left = indices[rates > edge]
    return np.r_[left, np.sort(indices[rates == edge])[: keep - len(left)]]


def probability(log0, rate):
    p = -np.expm1(log0)
    capped = p > rate
    p[capped] = rate[capped]
    log0[capped] = np.log1p(-p[capped])
    return p, log0


def histogram(p, z):
    slot = np.searchsorted(EDGES, p, side="right")
    return np.column_stack(
        [np.bincount(slot, weights=b, minlength=10) for b in (None, p, z)]
    ).ravel()


def increment(rates, log0, z):
    p, v = probability(log0, rates)
    return np.r_[
        np.dot(p - z, p - z), np.where(z > 0, np.log(p), v).sum(), histogram(p, z)
    ]


def changes(base, logs, ix, eta, obs, raw, regions, quad):
    if not len(ix):
        return
    n = obs[ix]
    z = (n > 0).astype(float)
    mu = base[ix]
    original = increment(mu, logs.copy(), z)
    outside = fill(base, ix)
    pool = np.r_[outside, ix]
    fixed = base[outside]
    for j, e in enumerate(eta.T):
        factor = np.exp(e)
        m = mu * factor
        delta = n * e + (mu - m)
        raw[j, :4] += [(m - mu).sum(), delta.sum(), z @ e, (n - z) @ e]
        extra = increment(m, logs * factor, z) - original
        raw[j, 4:6] += extra[:2]
        raw[j, 8:] += extra[2:]
        win = winners(np.r_[fixed, m], pool)
        raw[j, 6] = obs[win].sum()
        raw[j, 7] = (obs[win] > 0).sum()
        regions[:, j] += np.bincount(scored.REGION[ix], delta, minlength=len(regions))
        quad[:, j] += np.bincount(scored.SECTOR[ix], delta, minlength=4)


class Cache:
    def __init__(self, model):
        self.cache = {}
        self.model = model

    def __call__(self, keys):
        new = np.array(
            sorted(set(keys.tolist()).difference(self.cache)), dtype=np.int32
        )
        if len(new):
            self.cache.update(
                zip(new.tolist(), kernel.predict(self.model, new), strict=True)
            )
        if not len(keys):
            return np.empty((0, 4))
        return np.array([self.cache[i] for i in keys.tolist()])


def design(near, hist, t, s, h, soon, lookup):
    ix, k = encode(window(near, t, s), t, h, soon, hist)
    old, ctrl = encode(window(near, t - 28, s), t - 28, h, soon, hist)
    pair = np.r_[ix, old]
    unique, inv = np.unique(pair, return_inverse=True)
    vals = lookup(np.r_[k, ctrl])
    eff = np.zeros((len(unique), 5))
    eff[inv[: len(ix)], :4] = vals[: len(ix)]
    eff[inv[len(ix) :], 4] = vals[len(ix) :, 3]
    return unique, eff, ix


def run(key):
    h, y = key
    if y >= 2014 and not CHOICE.exists():
        raise ValueError("not locked")
    if y == 2026 and not (OUT / "replay.json").exists():
        raise ValueError("missing replay")
    started = monotonic()
    near, hist = tape(y)
    layers = old_layers(h, y)
    lookup = Cache(kernel.model(y))
    copy = list(REF) + [7] * 5 + [0] + [7] * 5 + [0]
    with np.load(scored.path(h, y)) as prev:
        t, labels, quarters = [prev[k] for k in ("t", "labels", "quarters")]
        daily = prev["daily"][:, :, copy].copy()
        cols = [0] + [i + 1 for i in copy]
        areas = prev["areas"][:, :, :, cols].copy()
        sectors = prev["sectors"][:, :, cols].copy()
    support = np.zeros((2, len(t), 6))
    for j, (d, soon, _) in enumerate(a.grids(h, y, False)):
        day = d["t"]
        assert day == t[j]
        q = quarters.searchsorted(int(day / 91.3125))
        for s in range(2):
            m, prob, scale = baseline(soon, day, s, h, layers)
            ix, e, actual = design(near, hist, day, s, h, soon, lookup)
            basevoid = logvoid(soon, day, s, h, layers, ix)
            if j % 80 == 0:
                np.testing.assert_allclose(
                    -np.expm1(basevoid), prob[ix], rtol=1e-11, atol=1e-14
                )
                np.testing.assert_allclose(
                    [m.sum(), prob.sum()],
                    [daily[s, j, BASE, 0], daily[s, j, BASE, 9::3].sum()],
                    atol=1e-8,
                    rtol=0,
                )
            obs = a.actual(d)
            support[s, j] = [
                len(actual),
                obs[actual].sum(),
                m[actual].sum(),
                (obs[actual] > 0).sum(),
                len(window(near, day, s)),
                prob[actual].sum(),
            ]
            for k, strength in enumerate(OPTIONS.values()):
                i = P + 6 * k
                for offsets, base, lv, sl in [
                    (e[:, :5], m, basevoid, slice(i, i + 5)),
                    (e[:, 3:4], soon, -scale * soon[ix], slice(i + 5, i + 6)),
                ]:
                    changes(
                        base,
                        lv,
                        ix,
                        strength * offsets,
                        obs,
                        daily[s, j, sl],
                        areas[s, q, :, sl.start + 1 : sl.stop + 1],
                        sectors[s, :, sl.start + 1 : sl.stop + 1],
                    )
    assert np.all(np.isfinite(daily)) and np.all(daily[:, :, :, 8::3].sum(-1) == N)
    assert np.all(daily[:, :, :, 10::3].sum(-1) == labels[:, 1, None])
    np.testing.assert_allclose(
        daily[:, :, :, 1],
        daily[:, :, :, 2] + daily[:, :, :, 3] + labels[:, 2, None] - daily[:, :, :, 0],
        atol=1e-7,
        rtol=0,
    )
    for z in (areas.sum((1, 2)), sectors.sum(1)):
        np.testing.assert_allclose(
            z[:, 1:], daily[:, :, :, 1].sum(1), atol=1.0e-7, rtol=0
        )
    o.pack(
        path(h, y),
        t=t,
        labels=labels,
        quarters=quarters,
        daily=daily,
        areas=areas,
        sectors=sectors,
        support=support,
    )
    print("scored", key, len(lookup.cache), round(monotonic() - started, 2), flush=True)
