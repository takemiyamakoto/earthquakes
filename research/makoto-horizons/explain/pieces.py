"""Recover the stored linear projection by subspace, without estimating any forecast coefficient."""

from concurrent.futures import ProcessPoolExecutor
import numpy as np
from extract import c, learn, H, HERE, path


def project(y, head, raw, m):
    model = c.read(c.OUT / f"fits/{y}-{head}.json")
    record = model["makoto"]
    d = len(model["beta"])
    widths = []
    for g in model["rules"]:
        widths.append(
            sum(
                len(v["units"])
                if "units" in v
                else len(c.oldfit.features(v, [np.zeros(1)] * 4))
                for k, v in g.items()
                if k in ("relu", "deep", "geometry")
            )
        )
    assert sum(widths) == len(record["alpha"])
    group = np.repeat(np.arange(len(widths)), widths)
    weights = np.eye(len(widths))[group] * np.array(record["alpha"])[:, None]

    def arrays(inputs):
        x = np.column_stack(
            [np.ones(len(inputs)), learn.standard(inputs, model["center"], model["sd"])]
        )
        b = learn.basis(model["rules"], x, "makoto") @ weights
        return x, b

    gram = np.eye(d) * 1e-6
    cross = np.zeros((d, len(widths)))
    for i in range(0, len(raw), 32768):
        sl = slice(i, i + 32768)
        x, b = arrays(raw[sl])
        w = m[sl] * np.exp((x @ model["beta"]).clip(-0.6, 0.6))
        gram += x.T @ (w[:, None] * x)
        cross += x.T @ (w[:, None] * b)
    proj = np.linalg.solve(gram, cross)
    error = float(np.max(abs(proj.sum(1) - record["remove"])))
    assert error < 1e-6, error
    x, b = arrays(learn.load(y))
    return b - x @ proj, error


def one(y):
    raw, mass = learn.trail(y)
    parts = []
    maximum = 0.0
    for j, key in enumerate(("first", "extra")):
        b, error = project(y, key, raw, mass[:, j])
        maximum = max(maximum, error)
        parts.append(b)
    del raw, mass
    pieces = np.stack(parts, axis=1)
    total = pieces.sum(2)
    out = np.zeros((2, 2, 2, 8))
    for ih, h in enumerate(H):
        with np.load(path(y, h)) as r:
            delta = r["coef"][:, [2, 5]] - r["coef"][:, [0, 3]]
            gradient = r["logs"][:, 1].sum(1) - r["mu"]
            factor = np.divide(
                delta, total, out=0.65 * r["coef"][:, [0, 3]], where=abs(total) > 1e-12
            )
            amount = pieces * factor[:, :, None]
            np.testing.assert_allclose(amount.sum(2), delta, atol=1e-10, rtol=0)
            out[ih] = np.einsum("sch,chg->shg", gradient, amount)
    print(y, maximum, flush=True)
    return out, maximum


if __name__ == "__main__":
    with ProcessPoolExecutor(2) as workers:
        records = list(workers.map(one, (*c.PERIOD["replay"], 2026)))
    pooled = {}
    summary = c.read(HERE / "results.json")
    for phase, rows in (("replay", records[:-1]), ("extension", records[-1:])):
        val = sum(r[0] for r in rows)
        pooled[phase] = {}
        for i, h in enumerate(H):
            pooled[phase][str(h)] = {}
            for j, s in enumerate(c.MODES):
                a = val[i, j]
                expected = summary[phase][str(h)][s]["separate-ridge"]["heads"]
                np.testing.assert_allclose(a.sum(1), expected, atol=1e-6, rtol=0)
                pooled[phase][str(h)][s] = a.tolist()
                print(phase, h, s, np.round(a.sum(0), 3))
    c.save(
        HERE / "pieces.json",
        dict(
            blocks=[r[0].tolist() for r in records],
            pooled=pooled,
            maxProjectionError=max(r[1] for r in records),
        ),
    )
