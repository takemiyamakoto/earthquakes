"""Repeat the complete declared selection on shifted and synthetic clocks."""
import numpy as np

from common import areas, components, waves, ratio, numeric, interval
from panel import DRAWS, FREQUENCIES, MARGINS, dump, OUTPUT, load


def phase_data(x):
    return {f: waves(components(x, f))[::2] for f in FREQUENCIES}


def shifted(x, rng, count):
    """Apply an identical day rotation within a UTC month. Hold events fixed."""
    key = x.time.astype("datetime64[D]").astype("datetime64[M]")
    _, first, inv = np.unique(key, return_index=True, return_inverse=True)
    offsets = rng.integers(x.days[first], size=(count, len(first)), dtype=np.int16)
    return offsets[:, inv]*8


def synthetic(x, phases, rng, count, beta):
    """Draw one hypothetical slot per target, respecting exclusions and M4 links."""
    m, a = phases[0]
    inject = (x.era[:, None] == 2) & x.neighbor & (a.real < 0)
    w = np.exp(-beta*inject*m.real)*x.ok
    cdf = np.cumsum(w, axis=1)
    cdf /= cdf[:, -1:]
    u = rng.random((len(x.time), count))
    index = np.array([np.searchsorted(c, v, side="right") for c, v in zip(cdf, u, strict=True)],
                     dtype=np.int16).T
    if not x.ok[np.arange(len(x.time)), index].all():
        raise ValueError("ineligible injected time")
    return index


def scan(x, phases, index, fixed):
    """Rebuild all labels, strata, weights and candidate statistics per draw."""
    ids = np.arange(len(x.time))
    groups = areas(x)
    out = {}
    neighbors = x.small if fixed else x.neighbor[ids, index]
    endpoint = x.original & (x.era != 1)
    early = x.era == 0
    for f, (m, delta) in phases.items():
        y, align = m.real[ids, index], delta.real[ids, index]
        # Since |cos(delta)| = sin(distance from 90 degrees),
        # a margin in degrees can be applied without arccos.
        for gap in MARGINS:
            tag = f"{f}/{gap}/"
            keep = abs(align) > np.sin(np.deg2rad(gap)) if gap else np.ones_like(y, bool)
            cases = keep & neighbors & (align < 0) & (x.era == 2)
            for key, area in {**groups, "external": x.external}.items():
                local = area & (x.era == 2)
                votes = cases[:, local]
                den = votes.sum(1)
                out[tag+"trough/"+key] = -ratio((votes*y[:, local]).sum(1), np.where(den >= 2, den, 0))

            # Original weights are shared across both phases, rebuilt
            # after imposing the margin and before splitting into halves.
            cells = np.zeros((len(index), len(x.center), 2, 2, 2))
            for i in range(len(x.center)):
                for e in (0, 1):
                    take = (x.cell == i) & endpoint & (early == (e == 0))
                    sub = keep[:, take]
                    share = x.weight[i]/np.maximum(sub.sum(1), 1)
                    for side in (0, 1):
                        votes = sub & ((align[:, take] < 0) == (side == 1))
                        cells[:, i, e, side, 0] = votes.sum(1)*share
                        cells[:, i, e, side, 1] = (y[:, take]*votes).sum(1)*share

            def contrast(v):
                a = ratio(v[..., 1], v[..., 0])
                return a[..., 1, 0] - a[..., 0, 0] - a[..., 1, 1] + a[..., 0, 1]
            by_cell = contrast(cells)
            for i, (a, b) in enumerate(x.center):
                out[tag+f"contrast/{a},{b}"] = by_cell[:, i]
            out[tag+"contrast/eleven"] = contrast(cells.sum(1))
            out[tag+"contrast/local"] = contrast(cells[:, [8, 10]].sum(1))
            out[tag+"contrast/north-south"] = by_cell[:, 10]-by_cell[:, 8]
    return list(out), np.stack(list(out.values()), axis=1)


def calibrate(null):
    good = np.isfinite(null)
    n = good.sum(0)
    mean = np.nansum(null, axis=0)/n.clip(min=1)
    sd = np.sqrt(np.nansum((null-mean)**2, axis=0)/(n-1).clip(min=1))
    active = (sd > 1.e-9) & (n > 1)
    def standardized(v):
        return np.divide(v-mean, sd, out=np.full_like(v, np.nan), where=active)
    z = abs(standardized(null))
    maximum = np.nanmax(z, axis=1)
    return standardized, z, maximum


def tail(v, ref):
    good = np.isfinite(ref)
    if not np.isfinite(v) or not good.any():
        return None
    return (1 + (ref[good] >= v-1.e-10).sum())/(1 + good.sum())


def comparison(names, actual, null):
    standardized, z, maximum = calibrate(null)
    obs = abs(standardized(actual))
    best = int(np.nanargmax(obs))
    rows = {}
    for j, name in enumerate(names):
        q = z[:, j]
        rows[name] = {"actual": numeric(actual[j]), "z_abs": numeric(obs[j]),
                      "null": interval(null[:, j]), "fixed_tail": tail(obs[j], q),
                      "max_tail": tail(obs[j], maximum)}
    return {"rows": rows, "winner": names[best], "winner_z_abs": obs[best],
            "tail": tail(obs[best], maximum), "max_null": interval(maximum),
            "tested": len(names), "supported_data": np.isfinite(obs).sum(),
            "supported_any_null": np.isfinite(z).any(0).sum()}


def wilson(n, total):
    z = 1.959963984540054
    p, c = n/total, z*z/total
    radius = z*np.sqrt(p*(1.-p)/total+c/(4.*total))
    return [max(0., (p+c/2-radius)/(1+c)), min(1., (p+c/2+radius)/(1+c))]


def power(samples, null):
    standardized, _, maximum = calibrate(null)
    best = np.nanmax(abs(standardized(samples)), axis=1)
    cutoff = np.sort(maximum)
    p = (len(cutoff)+1-np.searchsorted(cutoff, best-1.e-10))/(1+len(cutoff))
    count = (p <= .05).sum()
    return {"n": len(p), "rejections": count, "power": count/len(p), "wilson95": wilson(count, len(p))}


def run(x):
    fields = phase_data(x)
    names, obs = scan(x, fields, np.zeros((1, len(x.time)), dtype=int), fixed=True)
    true = obs[0]
    if (not np.isclose(true[names.index("0/0/contrast/local")], .06839403865788343, atol=1.e-9)
            or not np.isclose(true[names.index("0/10/contrast/6,127")], .0589, atol=.0001)):
        raise ValueError("phase selection failed to reproduce benchmark")
    def rerun(index, fixed):
        labels, values = scan(x, fields, index, fixed)
        if labels != names:
            raise ValueError("selection changed")
        return values
    rotated = rerun(shifted(x, np.random.default_rng(420731), DRAWS), True)
    rng = np.random.default_rng(420732)
    def draw(n, beta):
        return rerun(synthetic(x, fields, rng, n, beta), False)
    null = draw(999, 0)
    return {"calendar": comparison(names, true, rotated), "synthetic": comparison(names, true, null),
            "power": {str(b): power(draw(499, b), null) for b in (0, .5, 1, 2)}}


if __name__ == "__main__":
    result = run(load())
    dump(OUTPUT / "results/selection.json", result)
    print(result["power"])
