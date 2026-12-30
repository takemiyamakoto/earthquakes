"""Check the first and last completed issue at every horizon against stored replays."""

from collections import Counter
from datetime import timedelta
from hashlib import sha256
import json
import sys

import numpy as np

import place as p


def check_grid(data, obs, ref, support, score):
    cells = np.array(list(data["bycell"]), int)
    m = data["means"]["sequence"]
    expected = [
        len(cells),
        len(data["groups"]),
        obs[cells].sum(),
        np.count_nonzero(obs[cells]),
        m[cells].sum(),
    ]
    np.testing.assert_allclose(expected, support[:5], rtol=0, atol=1e-9)
    hit = obs > 0
    for method in p.METHODS[1:]:
        model = "makoto" if method == "placement" else method
        x = data["means"][method]
        gain = np.log(x / m)
        v = p.log_void(x, data["factors"])
        q = -np.expm1(v)
        order = np.argsort(-x, kind="stable")
        captures = []
        for k in (130, 1304, 6520):
            selected = obs[order[:k]]
            captures.extend([selected.sum(), np.count_nonzero(selected)])
        totals = [
            x.sum() - m.sum(),
            (obs * gain + m - x).sum(),
            gain[hit].sum(),
            ((obs - hit) * gain).sum(),
            ((q - hit) ** 2).sum(),
            np.log(q[hit]).sum() + v[~hit].sum(),
            *captures,
        ]
        np.testing.assert_allclose(
            totals, ref[score.NEW.index(model), :12], rtol=0, atol=1e-8
        )
        np.testing.assert_allclose(
            q, score.binary(x, data["factors"])[0], rtol=0, atol=1e-15
        )


def check_cities(h, k, day, panel, weekly, summary):
    rows = panel["horizons"][str(h)]
    assert rows["dates"][k] == day
    for j, city in enumerate(panel["cities"]):
        args = (city["lat"], city["lon"], h, day)
        hidden = p.query(*args)
        shown = p.query(*args, observed=True)
        outcome = shown.pop("observed")["epicenters"]
        assert outcome == rows["counts"][k][j] and shown == hidden
        summary["cityIntervals"] += 1
        summary["intervalsWithEvent"] += int(outcome > 0)
        json.dumps(hidden, allow_nan=False)
        for mode in p.MODES:
            case = hidden["scenarios"][mode]
            forecasts = case["forecasts"]
            summary["cityScenariosWithSupport"] += int(case["supported"] > 0)
            summary["cityScenariosWithPartialGroup"] += int(
                any(z["inside"] < z["size"] for z in case["groups"])
            )
            q = forecasts["soon"]["chance"]
            reference = rows[mode][k][j][panel["methods"].index("soon")]
            np.testing.assert_allclose(q, reference, atol=1e-8, rtol=0)
            summary["citySoonChances"] += 1
            if h == 7:
                assert (
                    weekly["dates"][k] == day
                    and hidden["cells"] == weekly["gridCells"][j]
                )
                for key, field in (
                    ("soon", "Soon"),
                    ("sequence", "sequence-half-makoto"),
                ):
                    expected = forecasts[key]["expected"]
                    target = weekly[mode][k][j][weekly["methods"].index(field)]
                    np.testing.assert_allclose(expected, target, atol=1e-9, rtol=0)
                    summary["weeklyCityCountMeans"] += 1


def clipping_sample(data):
    groups = [data["meta"][i] for i, ix in data["groups"].items() if len(ix) > 1]
    return dict(
        cells=len(data["bycell"]),
        clipped=sum(info["clipped"] for info in data["meta"].values()),
        multiCenterGroups=len(groups),
        lower=sum(g["sharedLimit"] == "lower" for g in groups),
        upper=sum(g["sharedLimit"] == "upper" for g in groups),
        matchesRidge=sum(g["matchesRidge"] for g in groups),
    )


def verify():
    if not __debug__:
        raise ValueError("Run with assertions enabled")
    o, _, learner, _ = p.modules()
    sys.path.insert(0, str(p.STUDY))
    import score_place as score

    panel = p.archived(o.SIX / "neighborhood/panel.json", o.SIX)
    weekly = p.archived(o.SIX / "weekly/results.json", o.SIX)
    assert panel["radiusKm"] == weekly["radiusKm"] == p.RADIUS
    assert panel["cities"] == weekly["cities"] and len(panel["cities"]) == 24
    assert tuple(o.MODES) == p.MODES
    summary = Counter()
    dates = {}
    diagnostic = {}
    for h in (1, 7, 30):
        periods = o.a.ledger(h, 2026)
        dates[h] = []
        diagnostic[h] = {}
        with np.load(score.path(h, 2026)) as inputs:
            np.testing.assert_array_equal([d["t"] for d in periods], inputs["days"])
            for k in (0, len(periods) - 1):
                day = p.EPOCH + timedelta(days=int(periods[k]["t"]))
                assert p.resolve(0, 0, h, str(day), False) == day
                dates[h].append(str(day))
                print("Checking", h, day, file=sys.stderr, flush=True)
                _, pair = p.frame(h, day)
                diagnostic[h][str(day)] = {
                    mode: clipping_sample(pair[mode][0]) for mode in p.MODES
                }
                obs = o.a.actual(periods[k]).astype(float)
                for s, mode in enumerate(p.MODES):
                    check_grid(
                        pair[mode][0],
                        obs,
                        inputs["daily"][s, k],
                        inputs["support"][s, k],
                        score,
                    )
                    summary["gridForecasts"] += len(p.METHODS) - 1
                    summary["gridProbabilities"] += (len(p.METHODS) - 1) * len(obs)
                check_cities(h, k, str(day), panel, weekly, summary)
    return dict(
        issues=dates,
        checks=summary,
        exploratoryClipping=diagnostic,
        modelSHA256=sha256(learner.modelpath(2026).read_bytes()).hexdigest(),
    )


if __name__ == "__main__":
    print(json.dumps(verify(), sort_keys=True, indent=2))
