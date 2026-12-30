"""Descriptive, unretuned display of the 2026 delayed replay. See SCENES.md."""

from datetime import date, timedelta
import numpy as np

from archive import N, WIDTH, START, LONG, OUT, daynum, read, save, table, actual, grids
from score import correction, blockpath
from model import standardized, response, design

RULES = {
    "dynamic": [
        "Soon rate and report age",
        "recent loading and concentration",
        "Soon relative to Next and the steady rate",
        "local fraction and regional share",
        "recent count and productivity",
        "Soon and steady rate",
        "rate change and contrast with Outlook",
        "acceleration and axis alignment",
        "distance and persistence",
        "largest magnitude and deep share",
    ],
    "fixed": [
        "steady rate and active quarters",
        "report frequency and magnitude mix",
        "active quarters and local contrast",
        "cell and regional forecast errors",
        "steady contrast and nearby magnitude mix",
        "deep and large event fractions",
        "older activity and recent trend",
        "historical M5+ frequency and persistence",
    ],
}


def around(c):
    ring = int(START.searchsorted(c, side="right")) - 1
    first = min(len(WIDTH) - 9, max(0, ring - 4))
    ids = []
    for i in range(first + 8, first - 1, -1):
        w = int(WIDTH[i])
        middle = int(w * (LONG[c] + 180) / 360)
        ids.extend(int(START[i]) + (middle + j) % w for j in range(-5, 6))
    assert len(set(ids)) == 99 and c in ids
    lat = np.degrees(np.arcsin((2 * START + WIDTH) / N - 1))
    return [
        [
            k,
            round(float(lat[int(START.searchsorted(k, side="right")) - 1]), 3),
            round(float(LONG[k]), 3),
        ]
        for k in ids
    ]


def explain(model, raw, weights):
    x = standardized(raw, model)
    a = (design(x) @ model["beta"]).clip(-0.8, 0.8)
    terms = []
    for pair in model["pairs"]:
        i, j = pair["axes"]
        terms.append(
            sum(
                factor * response(pair["rules"][key], x[:, i] / 32, x[:, j] / 32)
                for key, factor in (("deep", 0.4), ("relu", 0.3), ("geometry", 0.3))
            )
        )
    terms = np.column_stack(terms)
    strongest = np.argmax(abs(terms), axis=1)
    b = 0.8 * np.clip(a + 0.55 * np.clip(terms.sum(1), -0.55, 0.55), -0.8, 0.8)
    np.testing.assert_allclose(np.exp(0.8 * a), weights[:, 0], atol=1e-11, rtol=0)
    np.testing.assert_allclose(np.exp(b), weights[:, 2], atol=1e-11, rtol=0)
    return strongest


def run():
    base, rows, values = correction(1, 2026, 1, "mixed")
    steady = table("background", 1, 2026)["x"].astype(float)
    models = {k: read(OUT / f"models/1-2026-{k}.json") for k in RULES}
    with np.load(blockpath(1, 2026)) as data:
        times = data["t"]
        a, k = data["curves"][1, 2]
        q = float(data["q"])
        gap = data["gains"][1, :, 2] - data["gains"][1, :, 1]
    order = np.argsort(gap, kind="stable")
    focus = {
        "best": int(np.argmax(gap)),
        "median": int(order[len(gap) // 2]),
        "worst": int(order[0]),
        "july": int(np.where(times == daynum(2026, 7, 17))[0][0]),
    }
    needed = {
        j for f in focus.values() for j in range(max(0, f - 3), min(len(gap), f + 4))
    }
    store = {}
    for i, (day, m, _) in enumerate(grids(1, 2026, full=False)):
        if i in needed:
            assert times[i] == day["t"]
            store[i] = (m.copy(), actual(day))
    cases = {}
    for name, f in focus.items():
        frames = []
        m, n = store[f]
        weights = base.copy()
        mask = rows["day"] == times[f]
        weights[rows["cell"][mask]] = values[mask]
        delta = n * np.log(weights[:, 2] / weights[:, 1]) + m * (
            weights[:, 1] - weights[:, 2]
        )
        assert abs(delta.sum() - gap[f]) < 1e-9
        center = 81186 if name == "july" else int(np.argmax(np.abs(delta)))
        cells = around(center)
        ix = np.array([item[0] for item in cells])
        for j in range(max(0, f - 3), min(len(gap), f + 4)):
            m, n = store[j]
            mask = rows["day"] == times[j]
            _, loc, r = np.intersect1d(ix, rows["cell"][mask], return_indices=True)
            wt = base[ix]
            wt[loc] = values[mask][r]
            kind = np.zeros(len(ix), dtype=int)
            kind[loc] = 1 + (rows["z"][mask][r, 24] > 0).astype(int)
            strongest = np.zeros(len(ix), dtype=int)
            if np.any(kind == 0):
                strongest[kind == 0] = explain(
                    models["fixed"], steady[ix[kind == 0]], wt[kind == 0]
                )
            if len(loc):
                strongest[loc] = explain(
                    models["dynamic"], rows["z"][mask][r].astype(float) / 32, wt[loc]
                )
            assert np.all((kind > 0) == ((kind == 2) | (m[ix] >= 0.001)))
            rates = m[ix, None] * wt[:, :3]
            p = -np.expm1(-np.log1p(k * a * rates[:, 2]) / k)
            prev = -np.expm1(-q * rates[:, 2])
            out = [
                [
                    int(n[cell]),
                    int(kind[u]),
                    int(strongest[u]),
                    float(m[cell]),
                    *rates[u].tolist(),
                    float(prev[u]),
                    float(p[u]),
                ]
                for u, cell in enumerate(ix)
            ]
            day = str(date(1970, 1, 1) + timedelta(days=int(times[j])))
            frames.append(dict(day=day, globalGain=float(gap[j]), rows=out))
        cases[name] = dict(
            cells=cells,
            focus=int(np.where(ix == center)[0][0]),
            start=min(f, 3),
            frames=frames,
        )
        print(
            name,
            frames[min(f, 3)]["day"],
            center,
            round(gap[f], 6),
            round(delta[center], 6),
        )
    save(OUT / "scenes.json", dict(cases=cases, rules=RULES))


if __name__ == "__main__":
    run()
