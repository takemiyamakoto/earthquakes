"""Check if the count ranking persists for cell occupancy in 2026."""

import argparse
import hashlib
import json

import diagnose as d
import numpy as np
import world

EDGES = [1e-6, 1e-5, 1e-4, 1e-3, 0.01, 0.05, 0.10, 0.25, 0.50]
NAMES = ["Soon", "ridge", "cart", "deep"]


def contribution(mu, y, q):
    """Return positive scores or reductions in loss in favor of a forecast."""
    occupied = y > 0
    p = -np.expm1(-q * mu)
    count = -mu.copy()
    count[occupied] += y[occupied] * np.log(mu[occupied])
    binary = -q * mu
    binary[occupied] = np.log(p[occupied])
    brier = -((occupied - p) ** 2)
    return p, count, binary, brier


def interval(series):
    blocks = np.add.reduceat(series, np.arange(0, len(series), 7), axis=0)
    rng = np.random.default_rng(3)
    draws = rng.integers(0, len(blocks), size=(20000, len(blocks)))
    sampled = blocks[draws].sum(axis=1)
    denoms = sampled[:, :3]
    ranges = np.quantile(sampled[:, 3:] / denoms, [0.025, 0.975], axis=0)
    return dict(
        countPerEvent=ranges[:, 0].tolist(),
        binaryPerOccupied=ranges[:, 1].tolist(),
        brierReductionPerMillion=(ranges[:, 2] * 1e6).tolist(),
    )


def metrics(scores, band, n):
    pairs = band.sum(axis=0)
    return dict(
        count=scores[0],
        binary=scores[1],
        brier=-scores[2] / n,
        calibration=float(abs(band[:, 2] - band[:, 1]).sum() / pairs[2]),
        cells=int(pairs[0]),
        occupied=int(pairs[2]),
        expected=float(pairs[1]),
        bands=[
            dict(cells=int(a), expected=float(b), occupied=int(c)) for a, b, c in band
        ],
    )


def summary(year=2026):
    d.require(year == 2026, "Wrong year")
    traces = d.read(d.HERE / "comparison.json")["traces"]
    selected = traces["cart"]
    ledger = d.read(d.SHOWCASE / f"ledger-1-{year}.json")
    prior = d.read(d.SHOWCASE / f"ledger-1-{year - 2}.json")
    q = (100 + sum(v["occupied"] for v in prior)) / (100 + sum(v["n"] for v in prior))
    truth = d.labels()
    fit = d.RESULTS / f"models/1/{year}"
    bg = d.changes(d.read(fit / "background.json"), d.table(year, "background"))
    bg = {k: np.exp(v) for k, v in bg.items()}
    m = d.read(fit / "active.json")
    models = {}
    for mode in d.MODES:
        rows = d.table(year, "active" if mode == "ordinary" else "delayed")
        models[mode] = rows, {k: np.exp(v) for k, v in d.changes(m, rows).items()}
    bands = {mode: {k: np.zeros((10, 3)) for k in NAMES} for mode in d.MODES}
    scores = {mode: {k: np.zeros(3) for k in NAMES} for mode in d.MODES}
    series = {mode: [] for mode in d.MODES}
    point = {mode: {} for mode in d.MODES}
    for i, (issue, base) in enumerate(world.rates(ledger)):
        t = issue["t"]
        y = np.zeros(d.N, dtype=int)
        for c, hits in truth.get(t, {}).items():
            y[c] = len(hits)
        occupied = y > 0
        chosen = d.iso(t) == selected["date"]
        for mode, (rows, multipliers) in models.items():
            a, b = rows["day"].searchsorted([t, t + 1])
            c = rows["cell"][a:b]
            daily = {}
            for k in NAMES:
                if k == "Soon":
                    mu = base
                else:
                    mu = bg[k] * base
                    mu[c] = multipliers[k][a:b] * base[c]
                p, *v = contribution(mu, y, q)
                daily[k] = np.array([z.sum() for z in v])
                scores[mode][k] += daily[k]
                idx = np.searchsorted(EDGES, p, side="right")
                bands[mode][k] += np.column_stack(
                    [
                        np.bincount(idx, weights=x, minlength=10)
                        for x in (None, p, occupied)
                    ]
                )
                if chosen:
                    j = selected["cell"]
                    point[mode][k] = dict(
                        mu=float(mu[j]), p=float(p[j]), score=[float(z[j]) for z in v]
                    )
            series[mode].append(
                [issue["n"], issue["occupied"], d.N, *(daily["cart"] - daily["deep"])]
            )
    approved = d.read(d.RESULTS / "scores-extension-1.json")
    days = d.read(d.HERE / "daily.json")
    out = dict(
        status="secondary post hoc",
        q=q,
        edges=EDGES,
        date=selected["date"],
        cell=selected["cell"],
        events=selected["events"],
        order=["count", "binary", "negativeBrier"],
    )
    index = next(i for i, v in enumerate(ledger) if d.iso(v["t"]) == selected["date"])
    for mode in d.MODES:
        perf = {
            k: metrics(scores[mode][k].tolist(), bands[mode][k], len(ledger) * d.N)
            for k in NAMES
        }
        for k, key in [("Soon", "Soon"), ("deep", "forecast")]:
            brier = (
                approved["delayedBrier"]
                if k == "deep" and mode == "delayed"
                else approved[key]["brier"]
            )
            d.require(abs(perf[k]["brier"] - brier) < 1e-12, "Mismatch Brier")
            if mode == "ordinary" or k == "Soon":
                d.require(
                    abs(perf[k]["calibration"] - approved[key]["calibration"]) < 1e-9,
                    "Mismatch calibration",
                )
                d.require(
                    abs(perf[k]["count"] - approved[key]["score"]) < 1e-6,
                    "Mismatch count",
                )
        a = np.array(series[mode])
        target = a[:, 3:].sum(axis=0)
        d.require(abs(target[0] - days[mode]["gain"]) < 1e-7, "Original score mismatch")
        day = a[index, 3:]
        local = np.array(point[mode]["cart"]["score"]) - point[mode]["deep"]["score"]
        if mode == "ordinary":
            d.require(abs(local[0] - selected["contribution"]) < 1e-9, "Cell mismatch")
        out[mode] = dict(
            stats=perf,
            selected=point[mode],
            total=target.tolist(),
            local=local.tolist(),
            day=day.tolist(),
            omitDay=(target - day).tolist(),
            omitCell=(target - local).tolist(),
            ranges=interval(a),
        )
    return out


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--record", action="store_true")
    args = parser.parse_args()
    d.require(
        hashlib.sha256((d.HERE / "OCCURRENCE.md").read_bytes()).hexdigest()
        == (d.HERE / "OCCURRENCE.sha256").read_text().split()[0],
        "Changed secondary plan",
    )
    result = summary()
    path = d.HERE / "occupancy.json"
    if args.record:
        with path.open("x") as f:
            f.write(json.dumps(result, allow_nan=False, indent=2) + "\n")
    else:
        d.require(result == d.read(path), "Secondary result changed")
    for mode in d.MODES:
        print(mode, result[mode]["total"], result[mode]["ranges"])


if __name__ == "__main__":
    main()
