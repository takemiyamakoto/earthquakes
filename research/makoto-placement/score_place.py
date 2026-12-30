"""Score the locked forecast on every cell using unchanged off-support sums."""

import sys
import seal
import numpy as np
from time import monotonic
import origins as o
from origins import a, N, TMP, OUT, t, read
import allocation as g
import learn_place as m
# Loaded the placement seal before upstream modules modify sys.path.

NEW = ("sequence", *m.METHODS)
P = len(NEW)
K = NEW.index("makoto")
LIMITS = g.BUDGETS
GUARD = 1e-15
WIDTH = 4 + 2 + 6 + 3 * (len(g.CUTS) + 1)


def path(h, y):
    return TMP / f"placement-{h}-{y}.npz"


def hazard(p, two):
    return -np.log1p(-np.minimum(1 - GUARD, p)) / two


def binary(mean, haz):
    survival = -mean * haz
    chance = -np.expm1(survival)
    too_high = chance > mean
    chance[too_high] = mean[too_high]
    survival[too_high] = np.log1p(-chance[too_high])
    return chance, survival


def accounting(mean, haz, obs):
    p, v = binary(mean, haz)
    z = obs > 0
    b = np.searchsorted(g.CUTS, p, side="right")
    bands = np.column_stack(
        [np.bincount(b, weights=w, minlength=10) for w in (None, p, z)]
    )
    return np.r_[
        np.square(p - z).sum(), np.log(p[z]).sum() + v[~z].sum(), bands.ravel()
    ]


def best(values, ids, k):
    if len(ids) <= k:
        return ids.copy()
    split = len(ids) - k
    cut = np.partition(values, split)[split]
    left = ids[values > cut]
    return np.r_[left, np.sort(ids[values == cut])[: k - len(left)]]


def captures(values, ids, n):
    picks = ids
    stats = []
    for k in LIMITS[::-1]:
        picks = best(values[picks], picks, k)
        v = n[picks]
        stats.append([v.sum(), np.count_nonzero(v)])
    return np.array(stats[::-1]).ravel()


def tally(full, n, r, rates):
    ix = r["cell"]
    base = full["sequence"]
    start = float(base.sum())
    off = base.copy()
    off[ix] = -1.0
    outside = best(off, np.arange(N), LIMITS[-1])
    ids = np.r_[outside, ix]
    hz = hazard(full["p"], full["two"])
    fixed = accounting(base, hz, n) - accounting(r["mean"], r["hazard"], r["n"])
    actual = r["n"].astype(float)
    z = actual > 0
    ledger = np.zeros((P, WIDTH))
    areas = np.empty((t.r.NR, P))
    orig = base[ix]
    candidate = base.copy()
    for j, mu in enumerate(rates.T):
        candidate[ix] = mu
        log = np.log(mu / orig)
        gain = actual * log + orig - mu
        ledger[j, :4] = [
            mu.sum() - orig.sum(),
            gain.sum(),
            log[z].sum(),
            (actual - z) @ log,
        ]
        metric = fixed + accounting(mu, r["hazard"], actual)
        ledger[j, 4:6] = metric[:2]
        ledger[j, 6:12] = captures(candidate, ids, n)
        ledger[j, 12:] = metric[2:]
        areas[:, j] = np.bincount(t.r.REGION[ix], gain, minlength=t.r.NR)
    if abs(start - candidate.sum()) > 1e-9:
        raise ValueError("Mass shift")
    return ledger, areas


def run(key):
    h, y = key
    if not seal.LOCK.exists() or y >= 2026 and not (OUT / "replay.json").exists():
        raise ValueError("Phase")
    model = read(m.modelpath(y))
    assert model["year"] == y and model["through"] < y
    table = g.table_for(y)
    steady, _ = t.o.state(t.o.previous.load(y))
    schedule = a.ledger(h, y)
    days = np.asarray([d["t"] for d in schedule])
    quarters, bins = np.unique((days / 91.3125).astype(int), return_inverse=True)
    daily = np.zeros((2, len(days), P, WIDTH))
    areas = np.zeros((2, len(quarters), t.r.NR, P))
    support = np.zeros((2, len(days), 7))
    examples = []
    started = monotonic()
    for j, (d, soon, n, scenarios) in enumerate(o.frames(h, y)):
        assert d["t"] == days[j]
        for s, full in enumerate(scenarios):
            r = g.headings(full, h, s, d["t"], table, steady)
            ix = r["cell"]
            rates = np.column_stack((r["mean"], m.predict(model, r)))
            if not (np.isfinite(rates) & (rates > 0)).all():
                raise ValueError("Invalid rates")
            seg = g.groups(r)
            if len(r):
                total = np.add.reduceat(rates, seg, axis=0)
                if np.abs(total - total[:, [0]]).max() > 1e-10:
                    raise ValueError("Group")
            r["n"] = n[ix]
            daily[s, j], extra = tally(full, n, r, rates)
            areas[s, bins[j]] += extra
            support[s, j] = [
                len(r),
                len(seg),
                r["n"].sum(),
                np.count_nonzero(r["n"]),
                r["mean"].sum(),
                np.count_nonzero(r["x"][:, 10]),
                np.count_nonzero(r["x"][:, 11]),
            ]
            if j == 0:
                examples.append(extra)
    assert np.min(daily[:, :, :, 12::3]) >= 0
    np.testing.assert_array_equal(
        daily[:, :, :, 12::3].sum(3), np.full(daily.shape[:3], N)
    )
    np.testing.assert_allclose(
        daily[:, :, :, 1],
        daily[:, :, :, 2] + daily[:, :, :, 3] - daily[:, :, :, 0],
        atol=1e-9,
        rtol=0,
    )
    np.testing.assert_allclose(
        areas.sum((1, 2)), daily[:, :, :, 1].sum(1), atol=1e-9, rtol=0
    )
    with np.load(o.cov.path(y)) as archive:
        np.testing.assert_array_equal(daily[:, :, 0, 10:12], archive[str(h)][:, :, -2:])
    t.write(
        path(h, y),
        days=days,
        quarters=quarters,
        daily=daily,
        areas=areas,
        support=support,
        opening=examples,
    )
    print("scored", h, y, len(days), round(monotonic() - started, 2), flush=True)


if __name__ == "__main__":
    seal.verify()
    phase = sys.argv[1]
    if phase not in ("replay", "extension"):
        raise ValueError(phase)
    if phase == "extension":
        if not (OUT / "replay.json").exists():
            raise ValueError("Missing replay")
        m.fit(2026)
    t.c.parallel(run, [(h, y) for h in t.DAYS for y in o.PHASES[phase]], 5)
