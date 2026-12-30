"""Export all weekly 2026 comparisons with one outcome-blind neighborhood per issue."""

import numpy as np
import score_place as score
from score_place import g, m, o, t, a
import neighbors as geo


def rank(values):
    index = np.argsort(-values, kind="stable")
    ids = np.empty_like(index)
    ids[index] = np.arange(1, len(ids) + 1)
    return ids


def sample(d, full, s, n, r, model, points, ledger, ref):
    base = full["sequence"]
    new = base.copy()
    ix = r["cell"]
    new[ix] = m.predict(model, r)[:, score.K - 1]
    total = float(n @ np.log(new / base) + (base - new).sum())
    np.testing.assert_allclose(total, ledger[1], rtol=0, atol=1e-9)
    occupied = np.flatnonzero(n)
    rb, rm = rank(base), rank(new)
    np.testing.assert_array_equal(
        np.array(ref)[:, [0, 1, 4]],
        np.column_stack((occupied, n[occupied], rb[occupied])),
    )
    for i, b in enumerate(g.BUDGETS):
        picked = n[rm <= b]
        np.testing.assert_array_equal(
            [picked.sum(), np.count_nonzero(picked)], ledger[6 + i * 2 : 8 + i * 2]
        )
    start = g.groups(r)
    group = int(
        r["group"][start[np.add.reduceat(abs(new[ix] - base[ix]), start).argmax()]]
    )
    rows = r[r["group"] == group]
    day = d["t"]
    point = points[[group]]
    if s and day - point[0, 0] < 2:
        point = geo.provisional(point)
    origin, lat, lon, mag = point[0]
    unit = model["full"]
    x = rows["x"].astype(float) / 8
    linear = 0.8 * np.clip(x @ unit["beta"], -0.7, 0.7)
    nonlinear = 0.55 * np.clip(m.terms(x, unit, "makoto"), -0.5, 0.5)
    cells = rows["cell"]
    shift = (linear + nonlinear).clip(-0.72, 0.72)
    alpha = float(np.log(base[cells].sum() / (base[cells] @ np.exp(shift))))
    np.testing.assert_allclose(
        new[cells], base[cells] * np.exp(shift + alpha), atol=1e-14, rtol=1e-12
    )
    p, q = [score.binary(v[cells], rows["hazard"])[0] for v in (base, new)]
    clat = np.rad2deg(np.arcsin(geo.centers()[cells, 2]))
    markers = []
    for i, k in enumerate(cells):
        markers.append(
            dict(
                id=int(k),
                lat=float(clat[i]),
                lon=float(a.LONG[k]),
                a=float(base[k]),
                b=float(new[k]),
                ra=int(rb[k]),
                rb=int(rm[k]),
                p=float(p[i]),
                q=float(q[i]),
                linear=float(linear[i]),
                nonlinear=float(nonlinear[i]),
                observed=int(n[k]),
                x=rows["x"][i].tolist(),
            )
        )
    return dict(
        lat=float(lat),
        lon=float(lon),
        magnitude=float(mag),
        age=float(day - origin),
        offset=alpha,
        total=total,
        cells=markers,
        ranks=rm[occupied].tolist(),
        active=len(ix),
    )


def build():
    locked = o.read(o.OUT / "verdict.json")
    assert locked["selected"] == "makoto"
    record = o.read(o.HERE / "threshold/ranks.json")
    paper = dict(revised=[], delayed=[], fields=list(geo.NAMES))
    h, y = 7, 2026
    table = g.table_for(y)
    model = o.read(m.modelpath(y))
    steady, _ = t.o.state(t.o.previous.load(y))
    with np.load(o.TMP / "origins.npz") as tape:
        data = tape["x"]
    points = data[
        (data[:, 0] >= a.daynum(y) - 7) & (data[:, 0] < a.ledger(1, y)[-1]["t"])
    ]
    with np.load(score.path(h, y)) as tape:
        saved = tape["daily"]
    for j, (d, _, n, pair) in enumerate(o.frames(h, y)):
        for s, mode in enumerate(o.MODES):
            full = pair[s]
            r = g.headings(full, h, s, d["t"], table, steady)
            paper[mode].append(
                sample(
                    d,
                    full,
                    s,
                    n,
                    r,
                    model,
                    points,
                    saved[s, j, score.K],
                    record[mode][j],
                )
            )
    o.save(o.OUT / "weekly.json", paper)


if __name__ == "__main__":
    build()
