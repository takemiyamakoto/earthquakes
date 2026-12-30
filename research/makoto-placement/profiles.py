"""Descriptive diagnostics. Retrospective location masks never enter a forecast."""

import numpy as np
import assessment as j
import neighbors as geo
from score_place import o, t, g, m, a, K, binary, path

SLAB = o.ROOT / "data/reference/slab2.csv"
FIELDS = [
    "cells",
    "events",
    "occupied",
    "eligible",
    "mean",
    "newMean",
    "first",
    "repeat",
    "gain",
    "ridgeGain",
    "cartGain",
    "brierSaved",
    "logGain",
]
GROUPS = ["all", "active", "quiet", "deep", "outside"]


def footprint():
    lat, lon, depth = np.loadtxt(
        SLAB, usecols=(1, 2, 3), delimiter=",", skiprows=1, unpack=True
    )
    out = np.zeros(o.N, bool)
    out[geo.SP.cell(lat[depth >= 70], lon[depth >= 70])] = True
    return out


def history(y):
    with np.load(o.TMP / "origins.npz") as tape:
        raw = tape["x"]
    past = raw[
        (raw[:, 3] >= 5)
        & (raw[:, 0] >= a.daynum(y) - 30)
        & (raw[:, 0] < a.ledger(1, y)[-1]["t"])
    ]
    i, k = geo.links(geo.SP.xyz(past[:, 1], past[:, 2]), geo.index(), 100)
    return np.column_stack([past[i, 0], k])


def summarize(hot, deep, n, full, rows, rates):
    ix = rows["cell"]
    mu = full["sequence"]
    orig = mu[ix]
    new = rates[:, K - 1]
    y = n[ix]
    z = y > 0
    ratio = np.log(new / orig)
    off = np.ones(len(n), bool)
    off[ix] = False

    def gain(rate):
        return y * np.log(rate / orig) + orig - rate

    p, old_survival = binary(orig, rows["hazard"])
    q, k = binary(new, rows["hazard"])
    fields = [
        new - orig,
        z * ratio,
        (y - z) * ratio,
        gain(new),
        gain(rates[:, 0]),
        gain(rates[:, 1]),
        (p - z) ** 2 - (q - z) ** 2,
        np.where(z, np.log(q / p), k - old_survival),
    ]

    def sub(mask):
        use = mask[ix]
        delta, *stats = (v[use].sum() for v in fields)
        total = mu[mask].sum()
        return [
            mask.sum(),
            n[mask].sum(),
            np.count_nonzero(n[mask]),
            use.sum(),
            total,
            total + delta,
            *stats,
        ]

    return np.array([sub(mask) for mask in (np.ones(o.N, bool), hot, ~hot, deep, off)])


def compute(key):
    h, y = key
    deep = footprint()
    table = g.table_for(y)
    heavy = history(y)
    fit = o.read(m.modelpath(y))
    steady, _ = t.o.state(t.o.previous.load(y))
    counts = np.zeros((2, len(GROUPS), len(FIELDS)))
    with np.load(path(h, y)) as file:
        daily = file["daily"]
    for k, (d, _, n, pair) in enumerate(o.frames(h, y)):
        day = d["t"]
        hot = np.zeros(o.N, bool)
        hot[geo.subset(heavy, day - 30, day)[:, 1].astype(int)] = True
        for s, full in enumerate(pair):
            rows = g.headings(full, h, s, day, table, steady)
            out = summarize(hot, deep, n, full, rows, m.predict(fit, rows))
            np.testing.assert_allclose(
                out[0, 8:11], daily[s, k, [K, 1, 2], 1], rtol=0, atol=1e-9
            )
            counts[s] += out
    np.testing.assert_allclose(
        counts[:, 1] + counts[:, 2], counts[:, 0], atol=1e-8, rtol=1e-11
    )
    print("subsets", h, y, flush=True)
    return counts


def intervals(rows, seed):
    rng = np.random.default_rng(seed)
    n = len(rows)
    out = []
    for _ in range(100):
        idx = rng.integers(0, n, (20, n), dtype=np.int32)
        freq = np.bincount(
            (idx + n * np.arange(20)[:, None]).ravel(), minlength=n * 20
        ).reshape(20, n)
        sums = freq @ rows
        out.append(sums[:, 1:] / sums[:, [0]])
    return np.quantile(np.vstack(out), [0.025, 0.975], axis=0).T.tolist()


def stability(years, h, s, paper):
    units = {}
    keys = ["sequence", "ridge", "cart"]
    ids = [j.LABELS.index(k) + 1 for k in keys]
    for y in years:
        _, q, _, _, areas, _, _ = j.block(h, y, s)
        for i, b in enumerate(q):
            r = areas[i]
            arr = np.column_stack([r[:, 0], r[:, [j.TARGET + 1]] - r[:, ids]])
            units[int(b)] = units.get(int(b), 0) + arr
    cube = np.array(list(units.values()))
    data = cube.reshape(-1, len(keys) + 1)
    regional = cube.sum(0)
    bytime = cube.sum(1)
    agg = data.sum(0)
    draws = {str(seed): intervals(data, seed) for seed in (3, 19, 107)}
    for i, k in enumerate(keys):
        np.testing.assert_allclose(
            draws["3"][i], paper["methods"][k]["region"], atol=1e-11, rtol=0
        )

    def leave(x):
        result = agg - x
        return (result[:, 1:] / result[:, [0]]).min(0).tolist()

    return dict(
        against=keys,
        joint=draws,
        regionOmission=leave(regional),
        timeOmission=leave(bytime),
        regional=regional.tolist(),
        quarters=bytime.tolist(),
    )


def run():
    j.seal.verify()
    assert (o.OUT / "verdict.json").exists()
    data = dict(slab=o.digest(SLAB), footprint=int(footprint().sum()))
    for phase in ("replay", "extension"):
        years = o.PHASES[phase]
        paper = o.read(o.OUT / f"{phase}.json")
        tasks = [(h, y) for h in o.DAYS for y in years]
        parts = dict(zip(tasks, t.c.parallel(compute, tasks, 4), strict=True))
        data[phase] = {}
        for h in o.DAYS:
            data[phase][str(h)] = {}
            counts = sum(parts[h, y] for y in years)
            for s, name in enumerate(o.MODES):
                row = paper[str(h)][name]
                splits = {
                    k: dict(zip(FIELDS, r.tolist(), strict=True))
                    for k, r in zip(GROUPS, counts[s], strict=True)
                }
                assert splits["all"]["events"] == row["events"]
                np.testing.assert_allclose(
                    splits["all"]["brierSaved"] * 1e6 / row["cells"],
                    row["methods"]["sequence"]["brierSaved"],
                    atol=1e-9,
                    rtol=0,
                )
                data[phase][str(h)][name] = dict(
                    splits=splits, checks=stability(years, h, s, row)
                )
    o.save(o.OUT / "profiles.json", data)


if __name__ == "__main__":
    run()
