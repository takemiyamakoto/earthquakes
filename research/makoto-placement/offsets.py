"""Why did the magnitude of the absolute nonlinear term change? Diagnostics only."""

import numpy as np
from score_place import m, o, g


def describe(y, h):
    unit = o.read(m.modelpath(y))["full"]
    x = np.load(g.training_path(h, y))["x"].astype(float) / 8
    raw = m.terms(x, unit, "makoto")
    components = {}
    projection = -x @ unit["makoto"]["remove"]
    alpha = np.array(unit["makoto"]["alpha"])
    names = []
    for i, (axes, rule) in enumerate(zip(unit["axes"], unit["rules"], strict=True)):
        z = m.basis(x, dict(axes=[axes], rules=[rule]), "makoto")
        components[str(i)] = (z @ alpha[: z.shape[1]]).mean()
        names.append([unit_id for unit_id in axes])
        alpha = alpha[z.shape[1] :]
    assert not len(alpha)
    np.testing.assert_allclose(
        raw.mean(), sum(components.values()) + projection.mean(), atol=1e-12, rtol=0
    )
    return dict(
        axes=names,
        mean=float(raw.mean()),
        quantiles=np.quantile(raw, [0.05, 0.5, 0.95]).tolist(),
        byGroup=components,
        projection=float(projection.mean()),
    )


if __name__ == "__main__":
    d = {str(y): {str(h): describe(y, h) for h in o.DAYS} for y in range(2014, 2027, 2)}
    o.save(o.OUT / "offsets.json", d)
    for year, z in d.items():
        r = z["7"]
        print(
            year,
            [round(x, 3) for x in [r["mean"], *r["byGroup"].values(), r["projection"]]],
        )
