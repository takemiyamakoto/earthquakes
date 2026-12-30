"""Trace the locked model's first monthly issue in the extension."""

import numpy as np
from common import a, HERE, OUT, MODES, digest, factor, old, curves, p0, read, save
from spatial import AXES, GROUPS
from learn import load, ratios, standard, basis
from freeze import check


def chain(example):
    model = read(OUT / "fits/2026-extra.json")
    z = standard(load(2026), model["center"], model["sd"])
    values = z[:, GROUPS[5]]
    columns = basis(model["rules"], np.c_[np.ones(len(z)), z], "makoto")
    start = 0
    for g in model["rules"][:5]:
        start += len(g["relu"]["units"]) + len(g["deep"]["units"])
        start += len(a_tree(g["geometry"]))
    start += len(model["rules"][5]["relu"]["units"])
    units = model["rules"][5]["deep"]["units"]
    # Evaluate the three actual branches explicitly for every cell.
    level, old_contrast, four_years, one_year = values.T
    u = np.maximum(0, level - old_contrast + 2.625)
    v = np.maximum(0, level - old_contrast + u - 6.44140625)
    w = np.maximum(0, four_years - one_year + v + 2.08203125)
    assert len(units) == 3
    np.testing.assert_array_equal(columns[:, start : start + 3], np.c_[u, v, w])
    return dict(
        axes=[AXES[i] for i in GROUPS[5]],
        inputs=values[example].tolist(),
        units=units,
        activated=columns[example, start : start + 3].tolist(),
        coefficients=model["makoto"]["alpha"][start : start + 3],
    )


def a_tree(block):
    from common import oldfit

    return oldfit.features(block, [np.zeros(1)] * 4)


def trace():
    assert check() == "separate"
    assert digest(HERE / "TRACE.md") == (HERE / "TRACE.sha256").read_text().split()[0]
    d, soon, _ = next(a.grids(30, 2026, False))
    assert d["t"] == a.daynum(2026)
    f = ratios(2026)
    results = {}
    for s, key in enumerate(MODES):
        m = soon * factor(old(30, 2026, s), d["t"])
        p = p0(30, m, curves(30, 2026)[s])
        chances = p[:, None] + (p * (1 - p))[:, None] * (f[:, :3] - 1)
        more = (m - p)[:, None] * f[:, 3:6]
        totals = chances + more
        if s == 0:
            i = int(np.argmax(np.abs(totals[:, 2] - totals[:, 0])))
        results[key] = dict(
            anchor=float(m[i]),
            probability=float(p[i]),
            first=f[i, :3].tolist(),
            extra=f[i, 3:6].tolist(),
            chance=chances[i].tolist(),
            repeat=more[i].tolist(),
            count=totals[i].tolist(),
        )
    ring = int(a.START.searchsorted(i, side="right") - 1)
    lat = np.rad2deg(np.arcsin((2 * a.START[ring] + a.WIDTH[ring]) / a.N - 1))
    return dict(
        issue="2026-01-01",
        days=30,
        cell=i,
        lat=float(lat),
        lon=float(a.LONG[i]),
        forecast=results,
        order=["ridge", "CART", "Makoto"],
        soon=float(soon[i]),
        chain=chain(i),
        recorded=int(a.actual(d)[i]),
    )


if __name__ == "__main__":
    example = trace()
    save(OUT / "trace.json", example)
    print(example)
