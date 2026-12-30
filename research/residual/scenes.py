"""Build illustrative local windows after scoring. Never used in model selection."""

import csv
from datetime import date, timedelta
import math
import subprocess

import numpy as np

from independent import N, ROW, SHOWCASE, predict, rings
from study import CACHE, ROOT, OUT, put, read, seal

EPOCH = date(1970, 1, 1)
WIDTH = rings(320)
START = np.cumsum(WIDTH) - WIDTH
assert WIDTH.sum() == N


def issue(t):
    return str(EPOCH + timedelta(days=t))


def label(lat, lon):
    i = (
        np.searchsorted(
            START, int(N * (1 + math.sin(math.radians(lat))) / 2), side="right"
        )
        - 1
    )
    return int(START[i] + min(WIDTH[i] - 1, int((lon + 180) % 360 * WIDTH[i] / 360)))


def around(c):
    i = int(np.searchsorted(START, c, side="right") - 1)
    lon = (c - START[i] + 0.5) / WIDTH[i]
    assert 4 <= i < len(WIDTH) - 4
    for k in range(i + 4, i - 5, -1):
        w = int(WIDTH[k])
        lat = math.degrees(math.asin((2 * START[k] + w) / N - 1))
        for j in range(-5, 6):
            col = (int(w * lon) + j) % w
            x = (col + 0.5) / w
            offset = ((x - lon + 0.5) % 1 - 0.5) * w
            cell = int(START[k] + col)
            assert label(lat, 360 * x - 180) == cell
            yield cell, round(float(offset), 4), round(lat, 4), round(360 * x - 180, 4)


def outcomes(dates):
    records = {t: np.zeros(N, dtype=int) for t in dates}
    for name in ("history", "catalog"):
        with (ROOT / f"data/{name}.csv").open() as fp:
            for row in csv.DictReader(fp):
                t = row["time"][:10]
                if t in records and float(row["mag"]) >= 5:
                    records[t][
                        label(float(row["latitude"]), float(row["longitude"]))
                    ] += 1
    return records


def scenes(year, selected, labels, trace):
    fixed = np.memmap(CACHE / f"background-1-{year}.bin", mode="r", dtype=ROW)
    recent = np.memmap(CACHE / f"active-1-{year}.bin", mode="r", dtype=ROW)
    assert np.array_equal(fixed["cell"], np.arange(N))
    baseline = predict(read(OUT / f"models/1/{year}/background.json"), fixed["x"])
    model = read(OUT / f"models/1/{year}/active.json")
    past = read(SHOWCASE / f"ledger-1-{year - 2}.json")
    q = (100 + sum(d["occupied"] for d in past)) / (100 + sum(d["n"] for d in past))
    ledger = read(SHOWCASE / f"ledger-1-{year}.json")
    for mode, (t, n, gain) in selected:
        y = labels[issue(t)]
        idx = t - ledger[0]["t"]
        a = idx - idx % 24
        m = min(24, len(ledger) - a)
        d = ledger[idx]
        assert y.sum() == d["n"] == n and idx >= 0 and t == d["t"]
        raw = subprocess.check_output(
            ["zstd", "-dcq", SHOWCASE / f"world-1-{year}-{a:03d}.zst"]
        )
        encoded = np.frombuffer(raw, dtype="<u4").reshape(5, N, m)[4]
        mu = (
            np.bitwise_xor.accumulate(encoded, axis=1)
            .view("<f4")[:, idx - a]
            .astype(float)
            * d["level"][1]
        )
        assert abs(mu.sum() - d["level"][1] * d["due"][1]) < 1e-9
        lo, hi = recent["day"].searchsorted([t, t + 1])
        active = recent[lo:hi]
        cell = active["cell"]
        assert len(cell) == d["modeled"]
        assert np.array_equal(y[cell], active["y"])
        assert np.max(np.abs(mu[cell] - active["mu"])) < 1e-10
        seek = predict(model, active["x"])
        output = {}
        for k in ("deep", "ridge"):
            output[k] = baseline[k].copy()
            output[k][cell] = seek[k]
        live = np.zeros(N, dtype=bool)
        live[cell] = True
        delta = output["deep"]
        point = y * delta - mu * np.expm1(delta)
        assert abs(point.sum() - gain) < 1e-8
        if mode == "trace":
            c = trace["cell"]
            assert abs(mu[c] * np.exp(delta[c]) - trace["forecast"]) < 1e-10
        else:
            c = int(np.argmax(abs(point)))
        area = []
        for b, off, lat, lon in around(c):
            area.append(
                [
                    b,
                    off,
                    lat,
                    lon,
                    int(live[b]),
                    int(y[b]),
                    float(mu[b]),
                    float(output["ridge"][b]),
                    float(delta[b]),
                ]
            )
        assert area[49][0] == c
        yield dict(date=issue(t), mode=mode, gain=gain, observed=n, q=q, cells=area)


def main():
    seal()
    issues = read(OUT / "issues-replay-1.json")
    trace = read(OUT / "examples.json")["active"]
    selected = []
    for yr in range(2014, 2026):
        entries = sorted(
            [d for d in issues if issue(d[0]).startswith(str(yr))], key=lambda d: d[2]
        )
        assert len(entries) in (365, 366)
        for mode, i in [("loss", 0), ("middle", len(entries) // 2), ("gain", -1)]:
            selected.append((mode, entries[i]))
    selected.append(("trace", next(d for d in issues if issue(d[0]) == trace["date"])))
    labels = outcomes({issue(d[0]) for mode, d in selected})
    results = []
    for y in range(2014, 2026, 2):
        rows = [(mode, d) for mode, d in selected if int(issue(d[0])[:4]) in (y, y + 1)]
        results.extend(scenes(y, rows, labels, trace))
    assert len(results) == 37
    put(OUT / "scenes.json", results)
    for mode in ("gain", "middle", "loss", "trace"):
        rows = [d for d in results if d["mode"] == mode]
        d = max(rows, key=lambda d: abs(d["gain"])) if mode != "middle" else rows[-1]
        print(mode, d["date"], d["gain"], d["cells"][49])


if __name__ == "__main__":
    main()
