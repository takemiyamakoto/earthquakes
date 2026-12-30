"""Trace a predeclared, outcome-free example of the learned Deep correction."""

from datetime import date, timedelta
import math
import numpy as np
from independent import ROW, rings, predict
from study import CACHE, OUT, CHOICE, put, read, seal

ACTIVE = [
    "Soon daily log rate",
    "log Soon / Next",
    "log age",
    "largest magnitude",
    "log activity",
    "nearest distance",
    "log daily kernel loading",
    "narrow vs diffuse loading",
    "dominant share",
    "six-hour share",
    "deep share",
    "post-parent acceleration",
    "post-parent productivity",
    "local fraction",
    "cluster alignment",
    "local persistence",
]
BACKGROUND = [
    "log steady rate",
    "steady vs neighbors",
    "older count rate",
    "all count rate",
    "M5+ rate",
    "quarter recurrence",
    "quarters vs reports",
    "small vs large",
    "neighbor size mix",
    "three-year share",
    "deep fraction",
    "M6+ vs M5+",
    "local concentration",
    "quarters vs steady",
    "earlier count residual",
    "regional residual",
]


def center(c):
    w = rings(320)
    i = int(np.searchsorted(np.cumsum(w), c, side="right"))
    first = int(w[:i].sum())
    return [
        math.degrees(math.asin((2 * first + int(w[i])) / int(w.sum()) - 1)),
        360 * (c - first + 0.5) / int(w[i]) - 180,
    ]


def explain(h, yr, part):
    m = read(OUT / f"models/{h}/{yr}/{part}.json")
    rows = np.memmap(CACHE / f"{part}-{h}-{yr}.bin", mode="r", dtype=ROW)
    # Select by the absolute change in expected count, not its eventual success.
    # Only the active population has issue-level mu. Outside it we instead
    # use the largest change in log multiplier, irrespective of exposure.
    best = (-1, None)
    for i in range(0, len(rows), 50000):
        sample = rows[i : i + 50000]
        v = predict(m, sample["x"])
        metric = abs(v["deep"] - v["ridge"])
        if part == "active":
            metric = sample["mu"] * abs(np.exp(v["deep"]) - np.exp(v["ridge"]))
        j = int(metric.argmax())
        if metric[j] > best[0]:
            best = (metric[j], i + j)
    r = rows[best[1]]
    z = np.clip((r["x"].astype(float) - m["center"]) / m["sd"], -4, 4)
    raw = m["beta"][0] + sum(u * w for u, w in zip(z, m["beta"][1:], strict=True))
    anchor = float(np.clip(raw, -0.8, 0.8))
    traces = []
    labels = ACTIVE if part == "active" else BACKGROUND
    for proposal in m["extra"][3]:
        x = [int(math.copysign(math.floor(abs(v) * 512 + 0.5), v)) for v in z]
        hidden = proposal["basis"]["Makoto"]["proposal"]
        layers = []
        for k, u in enumerate(hidden["Chain"]["units"] if hidden != "None" else []):
            terms = []
            total = int(u["bias"])
            for j, w in u["terms"]:
                total += w * x[j]
                terms.append(
                    {
                        "name": labels[j] if j < 16 else "unit " + str(j - 15),
                        "value": x[j] / 512,
                        "weight": w,
                    }
                )
            x.append(max(0, total))
            layers.append(
                {
                    "bias": u["bias"] / 512,
                    "terms": terms,
                    "activation": x[-1] / 512,
                    "alpha": proposal["alpha"][k],
                }
            )
        removed = proposal["remove"][0] + sum(
            u * w for u, w in zip(z, proposal["remove"][1:], strict=True)
        )
        added = sum(u["activation"] * u["alpha"] for u in layers)
        traces.append(
            {
                "units": layers,
                "sum": added,
                "overlap": removed,
                "residual": float(np.clip(added - removed, -0.35, 0.35)),
            }
        )
    log = 0.75 * float(
        np.clip(anchor + sum(t["residual"] for t in traces) / 2, -0.8, 0.8)
    )
    actual = predict(m, r["x"][None, :])
    assert abs(log - actual["deep"][0]) < 1e-11
    c = int(r["cell"])
    result = dict(
        cell=c,
        latlon=center(c),
        block=yr,
        days=h,
        part=part,
        linear=0.75 * anchor,
        log=log,
        traces=traces,
    )
    if part == "active":
        result.update(
            date=str(date(1970, 1, 1) + timedelta(days=int(r["day"]))),
            Soon=r["mu"],
            ridge=r["mu"] * math.exp(0.75 * anchor),
            forecast=r["mu"] * math.exp(log),
            recorded=int(r["y"]),
        )
    return result


if __name__ == "__main__":
    seal()
    if read(CHOICE)["chosen"] != "deep":
        raise ValueError("This trace assumes the unrestricted Deep fit")
    put(
        OUT / "examples.json",
        {p: explain(1, 2024, p) for p in ("active", "background")},
    )
