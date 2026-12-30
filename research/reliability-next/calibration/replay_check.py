"""Independent NumPy check of all ten 2026 daily occurrence forecasts."""

from pathlib import Path
from datetime import date, timedelta
import importlib.util
import csv
import json
import math
import subprocess

import numpy as np

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
CACHE = ROOT / ".cache/residual/v1"
EARLIER = ROOT / "research/residual"
DATA = ROOT / ".cache/showcase/v1"
SPEC = importlib.util.spec_from_file_location(
    "prior_replay", EARLIER / "independent.py"
)
previous = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(previous)
EPOCH = date(1970, 1, 1)
START = date(2026, 1, 1)


def read(f):
    return json.loads(f.read_text())


def labels():
    w = previous.rings(320)
    starts = np.cumsum(w) - w
    result = {}
    with (ROOT / "data/confirm-2026.csv").open() as f:
        for row in csv.DictReader(f):
            if float(row["mag"]) < 5:
                continue
            t = date.fromisoformat(row["time"][:10])
            if not START <= t < date(2026, 12, 22):
                raise ValueError("Outside extension")
            lon = (180.0 + float(row["longitude"])) % 360.0
            s = math.sin(math.radians(float(row["latitude"])))
            band = int(
                np.searchsorted(starts, int(previous.N * (1.0 + s) / 2.0), side="right")
                - 1
            )
            cell = int(starts[band] + int(lon * w[band] / 360.0))
            result.setdefault((t - EPOCH).days, []).append(cell)
    return result


def direct(mu, y, q, slopes, edges):
    # Independent recurrence integrates successive slopes. No C++ or
    # native optimizer is used to recover the held coefficients.
    old = -np.expm1(-q * mu)
    high = old >= 0.5
    hazards = [q * mu, np.log1p(mu)]
    for s in slopes:
        value = s[0] * mu
        for i, t in enumerate([0.001, 0.01, 0.05, 0.25, 1.0, 4.0]):
            value += np.maximum(mu - t, 0.0) * (s[i + 1] - s[i])
        hazards.append(value)
    out = []
    for h in hazards:
        p = -np.expm1(-h)
        idx = np.searchsorted(edges[1:-1], p, side="right")
        cols = [np.bincount(idx, weights=w, minlength=10) for w in [None, p, y]]
        out.append(
            [
                np.square(p - y).sum(),
                np.log(p[y]).sum() - h[~y].sum(),
                high.sum(),
                p[high].sum(),
                y[high].sum(),
                np.square(p[high] - y[high]).sum(),
                *np.array(cols).T.ravel(),
            ]
        )
    return np.array(out)


def main():
    archive = read(HERE / "quarters.json")["blocks"]
    report = read(HERE / "results.json")
    s = report["fits"][-1]["slopes"]
    ledger = read(DATA / "ledger-1-2026.json")
    old = read(DATA / "ledger-1-2024.json")
    q = (100 + sum(d["occupied"] for d in old)) / (100 + sum(d["n"] for d in old))
    outcome = labels()
    active, delayed, background = [
        np.memmap(CACHE / f"{k}-1-2026.bin", mode="r", dtype=previous.ROW)
        for k in ("active", "delayed", "background")
    ]
    model = read(EARLIER / "results/models/1/2026/active.json")
    bg = read(EARLIER / "results/models/1/2026/background.json")
    fixed = np.exp(previous.predict(bg, background["x"])["deep"])
    total = {}
    for start in range(0, len(ledger), 24):
        days = ledger[start : start + 24]
        raw = subprocess.check_output(
            ["zstd", "-dcq", DATA / f"world-1-2026-{start:03d}.zst"]
        )
        enc = np.frombuffer(raw, dtype="<u4").reshape(5, previous.N, len(days))[4]
        # Decode without the vectorized cumulative-XOR function used in the run.
        bits = np.zeros(previous.N, dtype="<u4")
        for k, d in enumerate(days):
            bits ^= enc[:, k]
            mu = bits.view("<f4").astype(float) * d["level"][1]
            t = d["t"]
            day = EPOCH + timedelta(days=t)
            month = f"2026Q{1 + (day.month - 1) // 3}"
            y = np.zeros(previous.N, dtype=bool)
            y[outcome.get(t, [])] = True
            if y.sum() != d["occupied"]:
                raise ValueError(t)
            for name, rows in [("Soon", None), ("Deep", active), ("delayed", delayed)]:
                rate = mu
                if rows is not None:
                    a, b = rows["day"].searchsorted([t, t + 1])
                    sample = rows[a:b]
                    rate = mu * fixed
                    rate[sample["cell"]] = mu[sample["cell"]] * np.exp(
                        previous.predict(model, sample["x"])["deep"]
                    )
                slopes = [s[name]] + ([s["Deep"]] if name == "delayed" else [])
                score = direct(rate, y, q, slopes, report["edges"])
                total.setdefault((month, name), np.zeros_like(score))
                total[month, name] += score
    peak = 0.0
    for (month, name), actual in total.items():
        expected = np.array(archive[month][name])
        np.testing.assert_allclose(expected, actual, atol=1.0e-6, rtol=1.0e-11)
        peak = max(peak, float(np.max(abs(expected - actual))))
    print(
        "Verified",
        len(ledger),
        "issues and",
        sum(len(v) for v in total.values()),
        "curve-quarter summaries with maximum absolute discrepancy",
        peak,
    )


if __name__ == "__main__":
    main()
