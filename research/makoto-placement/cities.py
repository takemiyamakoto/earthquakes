"""Illustrate all 24 previously fixed cities. No choice by outcomes."""

import numpy as np
from examples import rank, geo, g, m, t, o, score


def export():
    maps = o.read(o.SIX / "weekly/maps.json")
    ref = o.read(o.SIX / "weekly/results.json")
    paper = o.read(o.OUT / "weekly.json")
    assert ref["dates"] == o.read(o.HERE / "threshold/ranks.json")["days"]
    comparison = {mode: [] for mode in o.MODES}
    sites = ref["cities"]
    result = dict(
        cities=sites,
        centers=maps["cells"],
        observed=ref["counts"],
        dates=ref["dates"],
        revised=[],
        delayed=[],
        sources={
            p: o.digest(o.SIX / "weekly" / p) for p in ("results.json", "maps.json")
        },
    )
    ids = [np.array([q["id"] for q in site]) for site in maps["cells"]]
    origins = geo.SP.xyz(
        np.array([s["lat"] for s in sites]), np.array([s["lon"] for s in sites])
    )
    i, x = geo.links(origins, geo.index(), 150)
    for k, where in enumerate(ids):
        np.testing.assert_array_equal(x[i == k], where)
    y, h = 2026, 7
    table = g.table_for(y)
    fit = o.read(m.modelpath(y))
    unit = fit["full"]
    steady, _ = t.o.state(t.o.previous.load(y))
    for j, (d, soon, n, pair) in enumerate(o.frames(h, y)):
        for s, mode in enumerate(o.MODES):
            full = pair[s]
            base = full["sequence"]
            rows = g.headings(full, h, s, d["t"], table, steady)
            ix = rows["cell"]
            new = base.copy()
            rates = m.predict(fit, rows)
            new[ix] = rates[:, score.K - 1]
            ridge = base.copy()
            ridge[ix] = rates[:, 0]
            indexes = np.concatenate(ids)
            comparison[mode].append(
                {int(k): float(ridge[k]) for k in indexes if ridge[k] != base[k]}
            )
            old_r, new_r = rank(base), rank(new)
            np.testing.assert_array_equal(new_r[n > 0], paper[mode][j]["ranks"])
            by_id = {int(k): a for a, k in enumerate(ix)}
            h0 = score.hazard(full["p"], full["two"])
            p, q = [score.binary(mu, h0)[0] for mu in (base, new)]
            x = rows["x"].astype(float) / 8
            linear = 0.80 * np.clip(x @ unit["beta"], -0.7, 0.7)
            nonlinear = 0.55 * np.clip(m.terms(x, unit, "makoto"), -0.5, 0.5)
            shifts = np.clip(linear + nonlinear, -0.72, 0.72)
            starts = g.groups(rows)
            norm = np.log(
                np.add.reduceat(base[ix], starts)
                / np.add.reduceat(base[ix] * np.exp(shifts), starts)
            )
            offset = np.repeat(norm, np.diff(np.r_[starts, len(ix)]))
            np.testing.assert_allclose(
                new[ix], base[ix] * np.exp(shifts + offset), rtol=1e-12
            )

            def point(k):
                data = [
                    float(base[k]),
                    int(old_r[k]),
                    float(p[k]),
                    int(n[k]),
                    int(new_r[k]),
                ]
                if k in by_id:
                    r = by_id[k]
                    data.extend(
                        [
                            float(new[k]),
                            float(q[k]),
                            float(linear[r]),
                            float(nonlinear[r]),
                            float(offset[r]),
                            rows["x"][r].tolist(),
                        ]
                    )
                return data

            cities = []
            for b, cells in enumerate(ids):
                np.testing.assert_array_equal(n[cells], maps["counts"][j][b])
                np.testing.assert_allclose(
                    [soon[cells].sum(), base[cells].sum()],
                    np.array(ref[mode][j][b])[[0, 5]],
                    rtol=1e-10,
                    atol=1e-12,
                )
                cities.append([point(k) for k in cells])
            result[mode].append(cities)
    o.save(o.OUT / "cities.json", result)
    o.save(o.OUT / "linear.json", comparison)


if __name__ == "__main__":
    export()
