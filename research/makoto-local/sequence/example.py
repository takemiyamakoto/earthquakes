"""Recreate one full-grid count issue, including signed local contributions."""

from functools import lru_cache
from itertools import islice
import numpy as np
import trail as t
import learner as l
import coverage_path as coverage
import sequence_report as sr
import policy as prior


@lru_cache(maxsize=1)
def tables(y, h):
    if y != 2026 or h not in t.DAYS or not t.LOCK.exists():
        raise ValueError("Use a completed 2026 interval")
    steady, _ = t.o.state(t.o.previous.load(y))
    effects, _ = t.activity.tables(y, h)
    f = coverage.fields(y, h, effects, steady, t.o.previous.ratios(y))
    model = t.c.read(l.modelpath(y))
    adapt = prior.grids(t.c.read(t.r.OUT / f"model-{y}.json"))["makoto"]
    return f, model, l.compile_lookups(model), adapt


@lru_cache(maxsize=2)
def source(y, h, i):
    return t.a.dynamic(h, y, i), t.inputs(h, y, i), t.r.get(h, y, i)


def explain(rows, model, lookup):
    u = t.decode(rows["state"])
    x = np.column_stack((np.ones(len(u)), u))
    beta, _, tables = lookup["makoto"]
    components = np.zeros((len(u), 1 + len(t.GROUPS)))
    components[:, 0] = 0.70 * np.clip(x @ beta, -0.65, 0.65)
    for j, weights in enumerate(model["history"]["makoto"]):
        idx = t.index(rows["state"], t.GROUPS[j])
        components[:, j + 1] = tables[j, idx] - x @ weights["remove"]
    # Split both clipping factors proportionately across their signed terms.
    components[:, 1:] *= (
        0.42 * 0.45 / np.maximum(0.45, np.abs(components[:, 1:].sum(1)))
    )[:, None]
    components *= (0.5 * 0.58 / np.maximum(0.58, np.abs(components.sum(1))))[:, None]
    return u, components


def frame(k, h=7, i=0):
    """Zero-based issue k. i=0 revised, 1 delayed. No downloads or refit."""
    y = 2026
    if i not in (0, 1) or not 0 <= k < len(t.a.ledger(h, y)):
        raise ValueError("Invalid scenario or issue")
    f, model, lookup, adaptive = tables(y, h)
    d, mu = next(islice(t.r.source(h, y), k, None))
    n = t.a.actual(d)
    raw, full, old = source(y, h, i)
    sl = t.slices(raw, d["t"])
    cells = raw["cell"][sl]
    rows = full[sl]
    np.testing.assert_array_equal(rows["n"], n[cells])
    base = mu * f[:, 1]
    p = t.c.p0(h, base, t.c.curves(h, y)[i])
    two = p + p * (1 - p) * (f[:, 2] - 1) + (base - p) * f[:, 3]
    rate = (
        two
        * (mu * f[:, 0] / two) ** 0.4
        * np.where(mu / (h * f[:, 4]) > 3, f[:, 6], f[:, 5])
    )
    rate[cells] = rows["mass"]
    two[cells] = old[sl]["mass"]
    u, components = explain(rows, model, lookup)
    delta = l.adjustments(rows, lookup)
    np.testing.assert_allclose(components.sum(1), delta[:, 2], atol=1.0e-12, rtol=0)
    forecasts = dict(Soon=mu, halfMakoto=rate, oldMakoto=two)
    for j, key in enumerate(l.NAMES[:4]):
        new = rate.copy()
        new[cells] *= np.exp(delta[:, j])
        forecasts[key] = new
    shift = prior.logmove(old[sl], adaptive)
    direct = two.copy()
    direct[cells] *= np.exp(shift)
    region = t.r.REGION[cells]
    before = np.bincount(region, two[cells])
    after = np.bincount(region, direct[cells])
    local = direct.copy()
    local[cells] *= before[region] / after[region]
    forecasts.update(adaptiveRegional=local, adaptiveDirect=direct)
    _, _, _, scores, _, _ = sr.load(h, y, i)
    for name, m in forecasts.items():
        gain = np.sum(n * np.log(m / mu) + mu - m)
        expected = scores[k, sr.NAMES.index(name)]
        np.testing.assert_allclose([m.sum(), gain], expected[:2], atol=1.0e-8, rtol=0)
    return dict(
        t=d["t"],
        ends=d["ends"],
        observed=n,
        forecasts=forecasts,
        cells=cells,
        features=u,
        terms=components,
    )


if __name__ == "__main__":
    import seal_sequence

    seal_sequence.check()
    for h in t.DAYS:
        for i in (0, 1):
            x = frame(0, h, i)
            print("checked", h, t.SCENARIOS[i], len(x["cells"]), flush=True)
