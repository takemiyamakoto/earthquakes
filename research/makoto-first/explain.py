"""Audit the learned trigger rule at a fixed example and compare annual probabilities."""

import numpy as np
from scipy.special import expit

from observations import (
    a,
    OUT,
    HERE,
    MODES,
    READ,
    SAVE,
    SHAPE,
    mark_inputs,
    mark_code,
    grids,
    previous,
)
import fit
from seal import check


def explain():
    assert a.digest(HERE / "TRACE.md") == (HERE / "TRACE.sha256").read_text().split()[0]
    opt = check()
    strength = 0.5 if opt == "half" else 1.0
    model = fit.model(2026, "mark")
    fields = mark_inputs(np.arange(np.prod(SHAPE)), 30)
    x = np.column_stack(
        (np.ones(len(fields)), previous.standard(fields, model["center"], model["sd"]))
    )
    hidden = fit.basis(model["rules"], model["groups"], x, "makoto")
    first = model["rules"][0]["deep"]["units"]
    start = len(model["rules"][0]["relu"]["units"])
    # The 2026 first group uses log count, duration, activation and steady rate.
    level, _, activation, steady = x[:, 1:5].T
    u = np.maximum(0, steady + 1.11328125)
    v = np.maximum(0, level - steady + u - 2.498046875)
    w = np.maximum(0, -activation - steady + v - 2.65625)
    assert len(first) == 3
    np.testing.assert_array_equal(
        np.column_stack((u, v, w)), hidden[:, start : start + 3]
    )
    table, marks = fit.tables(2026, 30)
    result = {}
    scene = READ(OUT / "scenes.json")["worst"]
    i = scene["cells"][49][0]
    assert i == 49330
    for s, d, _, _, _, blend, hot, relative, report, profile in grids(30, 2026):
        if d["t"] != a.daynum(2026, 9, 28):
            continue
        change = strength * table[i, 5 if hot[i] else 2]
        m = blend[i] * np.exp(change)
        code = int(mark_code(m, relative[i], int(report[i]), int(profile[i])))
        xx = x[code]
        linear = xx @ model["beta"]
        projected = (
            hidden[code] @ model["makoto"]["alpha"] - xx @ model["makoto"]["remove"]
        )
        q = expit(fit.ORIGIN + np.clip(linear + np.clip(projected, -0.8, 0.8), -4, 4))
        upper = -np.expm1(-m)
        np.testing.assert_allclose(q, marks[code, 2], rtol=0, atol=1.0e-14)
        actual = scene["frames"][scene["start"]][MODES[s]][49]
        np.testing.assert_allclose([m, q * upper], actual[8:10], rtol=0, atol=1.0e-14)
        result[MODES[s]] = dict(
            issuedMean=float(m),
            blend=float(blend[i]),
            hot=bool(hot[i]),
            countShift=float(change),
            input=xx[1:].tolist(),
            logitStart=fit.ORIGIN,
            linear=float(linear),
            projected=float(projected),
            ceiling=float(upper),
            code=code,
            firstThree=[float(z[code]) for z in [u, v, w]],
            q=marks[code].tolist(),
            probabilities=(upper * marks[code]).tolist(),
        )
    assert len(result) == 2
    return dict(
        issue="2026-09-28",
        cell=i,
        model=opt,
        deep=first,
        weights=model["makoto"]["alpha"][start : start + 3],
        verifiedRows=len(fields),
        result=result,
    )


def counts():
    order = READ(OUT / "verdict.json")["order"]
    out = {}
    for phase in ("replay", "extension"):
        out[phase] = {}
        for h, block in READ(OUT / f"{phase}.json").items():
            out[phase][h] = {}
            for mode, values in block.items():
                a = values["years"].values()
                out[phase][h][mode] = {
                    k: dict(
                        brier=sum(v["brier"][j] > 0 for v in a),
                        log=sum(v["binary"][j] > 0 for v in a),
                        both=sum(v["brier"][j] > 0 and v["binary"][j] > 0 for v in a),
                        high=values["methods"][k]["bands"][-1],
                    )
                    for j, k in enumerate(order)
                }
    return out


if __name__ == "__main__":
    SAVE(OUT / "trace.json", explain())
    SAVE(OUT / "probability.json", counts())
