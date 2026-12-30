"""Inspect the two pre-specified first-issue allocations. Descriptive only."""

import hashlib
import numpy as np

import fields as f
import learn as l


def inspect(h, model):
    d, m, z, cells, q = next(f.samples(h, 2026))
    day, daily, _ = next(f.data.grids(1, 2026, False))
    assert f.timely(d, day) == h and d["t"] == f.data.daynum(2026)
    blocks = l.daily(model)
    (beta, lookup), _ = blocks
    alternate = z.copy()
    alternate[cells] = q
    views = {}
    for mode, x in zip(("revised", "delayed"), (z, alternate), strict=True):
        logits = l.forecast(x, *blocks)
        allocation = m[:, None] * l.normalize(m, np.exp(logits), f.REGIONS)
        views[mode] = (x, logits, allocation)
    pred = views["delayed"][2]
    cell = int(np.argmax(abs(pred[:, 0] - pred[:, 3])))
    members = f.REGIONS == f.REGIONS[cell]
    a = f.data
    ring = int(a.START.searchsorted(cell, side="right") - 1)
    lat = np.degrees(np.arcsin((2 * a.START[ring] + a.WIDTH[ring]) / a.N - 1))
    result = dict(
        cell=cell,
        lat=float(lat),
        lon=float(a.LONG[cell]),
        cellsInRegion=int(members.sum()),
        soon=float(m[cell]),
        oneDay=float(daily[cell]),
        regionCount=float(m[members].sum()),
        regionOneDay=float(daily[members].sum()),
        decayCoefficients=beta[1:3].tolist(),
    )
    for mode, (x, logits, allocation) in views.items():
        expected = allocation[cell]
        np.testing.assert_allclose(
            allocation[members].sum(0), m[members].sum(), rtol=0, atol=1e-10
        )
        code = f.indices(x[[cell]])[0]
        pair = 0.4 * lookup[np.arange(f.NP), code, 0]
        linear = 0.8 * x[cell] @ beta[1:] / 16
        np.testing.assert_allclose(
            np.clip(linear + pair.sum(), -0.5, 0.5), logits[cell, 0], atol=1e-12, rtol=0
        )
        local = logits[cell, 0] - logits[cell, 1]
        gain = np.log(expected[0] / expected[1])
        result[mode] = dict(
            counts=dict(zip(l.METHODS, expected.tolist(), strict=True)),
            quantized=(x[cell] / 16).tolist(),
            pairLogTerms=pair.tolist(),
            largest=int(np.argmax(abs(pair))) + 1,
            linearDecay=float(0.8 * x[cell, :2] @ beta[1:3] / 16),
            preCenterLogDifference=float(local),
            logCenterDifference=float(gain - local),
            finalLogDifference=float(gain),
        )
    # Only after choosing the location and calculating all rates.
    result["observed"] = int(f.data.actual(d)[cell])
    return result


if __name__ == "__main__":
    assert (
        hashlib.sha256((f.HERE / "EXAMPLE.md").read_bytes()).hexdigest()
        == (f.HERE / "EXAMPLE.sha256").read_text().split()[0]
    )
    assert f.data.read(f.LOCK)["choice"] == "local"
    model = f.data.read(f.OUT / "model-2026.json")
    results = {str(h): inspect(h, model) for h in f.H}
    f.data.save(f.OUT / "example.json", results)
    for h, t in results.items():
        print(h, t["cell"], t["observed"], t["delayed"]["counts"])
