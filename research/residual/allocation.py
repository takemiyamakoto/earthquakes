"""Post hoc score identities. Reconstruct issue totals from unreduced grids."""

from concurrent.futures import ProcessPoolExecutor
import subprocess
import json
import numpy as np
from independent import ROW, N, predict, SHOWCASE
from study import read, put, OUT, CACHE, seal

METHODS = ("ridge", "cart", "deep")


def estimate(rows, part, year):
    m = read(OUT / f"models/1/{year}/{part}.json")
    vals = []
    for i in range(0, len(rows), 65536):
        pred = predict(m, rows["x"][i : i + 65536])
        vals.append(np.column_stack([pred[k] for k in METHODS]))
    return np.concatenate(vals)


def reconstruct(year):
    fixed = np.memmap(CACHE / f"background-1-{year}.bin", mode="r", dtype=ROW)
    recent = np.memmap(CACHE / f"active-1-{year}.bin", mode="r", dtype=ROW)
    ledger = read(SHOWCASE / f"ledger-1-{year}.json")
    bg = estimate(fixed, "background", year)
    changes = estimate(recent, "active", year)
    active = recent["y"] @ changes - recent["mu"] @ np.expm1(changes)
    total = active + fixed["y"] @ bg - fixed["mu"] @ np.expm1(bg)
    targets = read(OUT / f"gains-1-{year}.json")
    assert (
        max(abs(total[j] - targets["gains"][key]) for j, key in enumerate(METHODS))
        < 1e-7
    )
    grid = np.exp(bg)
    totals = []
    byday = recent["day"]
    for start in range(0, len(ledger), 24):
        days = ledger[start : start + 24]
        m = len(days)
        raw = subprocess.check_output(
            ["zstd", "-dcq", SHOWCASE / f"world-1-{year}-{start:03d}.zst"]
        )
        encoded = np.frombuffer(raw, dtype="<u4").reshape(5, N, m)[4]
        rates = (
            np.bitwise_xor.accumulate(encoded, axis=1).view("<f4").T.astype(np.float64)
        )
        rates *= np.array([d["level"][1] for d in days])[:, None]
        original = rates.sum(axis=1)
        all_cells = rates @ grid
        for k, d in enumerate(days):
            t = d["t"]
            lo, hi = byday.searchsorted([t, t + 1])
            r = recent[lo:hi]
            assert (
                len(r) == d["modeled"]
                and abs(original[k] - d["level"][1] * d["due"][1]) < 1e-9
            )
            assert np.max(np.abs(r["mu"] - rates[k, r["cell"]])) < 1e-10
            all_cells[k] += r["mu"] @ (np.exp(changes[lo:hi]) - grid[r["cell"]])
        counts = np.array([d["n"] for d in days])[:, None]
        same = original[:, None]
        global_count = counts * np.log(all_cells / same) - (all_cells - same)
        totals.append(np.column_stack((same, all_cells, global_count)))
    v = np.vstack(totals)
    return {
        "start": year,
        "methods": {
            name: {
                "expected": float(v[:, j + 1].sum()),
                "total": float(total[j]),
                "count": float(v[:, j + 4].sum()),
                "placement": float(total[j] - v[:, j + 4].sum()),
            }
            for j, name in enumerate(METHODS)
        },
    }


def main():
    seal()
    out = {}
    with ProcessPoolExecutor(max_workers=4) as pool:
        blocks = list(pool.map(reconstruct, range(2014, 2027, 2)))
    for phase, sample in (("replay", blocks[:-1]), ("extension", blocks[-1:])):
        score = read(OUT / f"scores-{phase}-1.json")
        n = score["Soon"]["counts"]["events"]
        pooled = {
            key: {
                k: sum(d["methods"][key][k] for d in sample)
                for k in ["expected", "count", "placement", "total"]
            }
            for key in METHODS
        }
        assert (
            abs(pooled["deep"]["expected"] - score["forecast"]["counts"]["expected"])
            < 1e-5
        )
        for key in METHODS:
            assert abs(pooled[key]["total"] / n - score["gains"][key]["gain"]) < 1e-8
        pairs = {}
        if len(sample) > 1:
            years = list(score["years"].values())
            # Additional, paired whole-year sensitivity. Reuse one draw matrix.
            draws = np.random.default_rng(3).integers(
                0, len(years), size=(20000, len(years))
            )
            weights = np.array([y["events"] for y in years])
            for k in ("Soon", "ridge", "cart"):
                delta = np.array(
                    [a["deep"] - (a[k] if k != "Soon" else 0) for a in years]
                )
                values = (delta * weights)[draws].sum(1) / weights[draws].sum(1)
                pairs[k] = dict(
                    positive=int((delta > 0).sum()),
                    range=np.quantile(values, [0.025, 0.975]).tolist(),
                )
        out[phase] = dict(events=n, pooled=pooled, blocks=sample, years=pairs)
        print(phase, n, json.dumps(pooled), json.dumps(pairs), flush=True)
    file = OUT / "allocation.json"
    if file.exists():
        old = read(file)
        for phase in out:
            for name in METHODS:
                for k, v in old[phase]["pooled"][name].items():
                    assert abs(out[phase]["pooled"][name][k] - v) < 1e-7
    else:
        put(file, out)


if __name__ == "__main__":
    main()
