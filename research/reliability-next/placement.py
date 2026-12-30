"""Post hoc score decomposition. The predeclared tests remain unchanged."""

import numpy as np

from archive import OUT, PHASES, SCENARIOS, read, save
from score import METHODS, blockpath


def analyze(phase, scenario, data):
    raw = np.concatenate([a["raw"][scenario] for a in data])
    g = np.concatenate([a["gains"][scenario] for a in data])
    totals = raw[:, 4::3]
    n, soon = raw[:, [0]], raw[:, [1]]
    np.testing.assert_allclose(
        raw[:, 5::3] + raw[:, 6::3] + soon - totals, g, atol=1e-7, rtol=0
    )
    count = n * np.log(totals / soon) + soon - totals
    spatial = g - count
    z = np.column_stack((n, g[:, 2], g[:, [2]] - g))
    week = np.add.reduceat(z, np.arange(0, len(z), 7))
    assert week[:, 0].min() > 0
    omit = week.sum(0) - week
    without = omit[:, 1:] / omit[:, [0]]
    rng = np.random.default_rng(3)
    draws = np.vstack(
        [week[rng.integers(0, len(week), (100, len(week)))].sum(1) for _ in range(200)]
    )
    low, high = np.quantile(draws[:, 1:] / draws[:, [0]], [0.025, 0.975], axis=0)
    prior = read(OUT / f"{phase}.json")[SCENARIOS[scenario]]["1"]["methods"]
    result = {}
    for i, k in enumerate(("Soon", *METHODS)):
        if k == "selected":
            continue
        a, b = (
            m[:, 2].sum() - (m[:, i - 1].sum() if i else 0.0) for m in (count, spatial)
        )
        gain = prior[k]["selectedMinus"] if i else prior["selected"]["gain"]
        assert abs((a + b) / n.sum() - gain) < 1e-9
        result[k] = dict(
            gain=gain,
            totalNats=float(a),
            placementNats=float(b),
            weekRange=[float(low[i]), float(high[i])],
            weeksWon=int((week[:, i + 1] > 0).sum()),
            weeks=len(week),
            omit=[float(without[:, i].min()), float(without[:, i].max())],
        )
    return result


def run():
    results = {}
    for phase in ("replay", "extension"):
        data = []
        for y in PHASES[phase]:
            with np.load(blockpath(1, y)) as tape:
                data.append({k: tape[k] for k in ("gains", "raw")})
        results[phase] = {s: analyze(phase, i, data) for i, s in enumerate(SCENARIOS)}
        for s, row in results[phase].items():
            for k in ("Soon", "ridge", "cart"):
                v = row[k]
                print(
                    phase,
                    s,
                    k,
                    round(v["totalNats"], 3),
                    round(v["placementNats"], 3),
                    np.round(v["weekRange"], 6),
                    np.round(v["omit"], 6),
                )
    save(OUT / "placement.json", results)


if __name__ == "__main__":
    run()
