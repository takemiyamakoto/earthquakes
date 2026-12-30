"""Exact additive attribution for the already selected regional contrast."""

from collections import defaultdict
import numpy as np
import records as r
import policy as p
import run
import lock

ACTIONS = ("time", "versusSoon", "versusDirect", "versusSteady")
REFERENCES = ("separate-makoto", "local-ridge")


def proportional(a, cap):
    total = a.sum(1)
    a *= np.divide(cap, np.maximum(np.abs(total), cap))[:, None]
    return a


def sources(rows, functions):
    idx = rows["bin"]
    g = rows["g"].astype(float) / 64.0
    affine, learned = functions
    z = 0.65 * g * affine[idx]
    if learned is not None:
        z += 0.4 * proportional(g * learned[idx], 0.3)
    terms = proportional(z, 0.42)
    np.testing.assert_allclose(
        terms.sum(1), p.logmove(rows, functions), rtol=0, atol=1.0e-12
    )
    return terms


def allocation(b, m, z, counts, idx):
    # log1p handles tiny changes if the forecasts nearly coincide.
    delta = m - b
    log = np.log1p(delta / b)
    weights = np.divide(delta, log, out=b.copy(), where=log != 0)
    assert weights.min() > 0
    denominator = np.bincount(idx, weights)
    per_group = np.bincount(idx, counts.astype(float))
    # Sum y*(z - weighted_mean(z)) via the transposed operation.
    residual = counts - weights * (per_group[idx] / denominator[idx])
    values = residual @ z
    expected = float(np.dot(log, counts) - delta.sum())
    np.testing.assert_allclose(values.sum(), expected, atol=2.0e-9, rtol=0)
    return values


def compute(rows, grids):
    m = rows["mass"].copy()
    idx = rows["day"].astype(int) * r.NR + rows["region"]
    terms = sources(rows, grids["makoto"])
    result = m * run.conserve(m, np.exp(terms.sum(1)), idx)[0]
    a = allocation(m, result, terms, rows["y"], idx)
    linear = sources(rows, grids["ridge"])
    ridge = m * run.conserve(m, np.exp(linear.sum(1)), idx)[0]
    b = allocation(ridge, result, terms - linear, rows["y"], idx)
    return np.stack((a, b))


def report(phase):
    data = r.c.read(r.OUT / f"{phase}.json")
    accum = defaultdict(lambda: np.zeros((2, 4)))
    for y in r.PHASES[phase]:
        grids = p.grids(r.c.read(p.modelpath(y)))
        for h in r.H:
            for s in range(2):
                accum[h, s] += compute(r.get(h, y, s), grids)
        print("attributed", y, flush=True)
    out = {}
    for (h, s), raw in accum.items():
        name = r.SCENARIOS[s]
        old = data[name][str(h)]
        result = {}
        for ref, v in zip(REFERENCES, raw, strict=True):
            gain = v / old["events"]
            difference = gain.sum() - old["local"]["comparisons"][ref]["delta"]
            assert abs(difference) < 1.0e-11
            result[ref] = dict(zip(ACTIONS, gain.tolist(), strict=True))
        out.setdefault(name, {})[str(h)] = result
    return out


if __name__ == "__main__":
    lock.check()
    assert (
        r.c.digest(r.HERE / "ATTRIBUTION.md")
        == (r.HERE / "ATTRIBUTION.sha256").read_text().split()[0]
    )
    assert r.c.read(r.LOCK)["state"]["selection"]["choice"] == "local"
    r.c.save(r.OUT / "attribution.json", {phase: report(phase) for phase in r.PHASES})
