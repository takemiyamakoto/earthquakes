"""Descriptive full-grid daily top-area capture. No model fitting."""

import hashlib
import os
import sys
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path

os.environ["VECLIB_MAXIMUM_THREADS"] = "1"
os.environ["OPENBLAS_NUM_THREADS"] = "1"
os.environ["OMP_NUM_THREADS"] = "1"
HERE = Path(__file__).resolve().parent
import numpy as np  # noqa: E402

sys.path.insert(0, str(HERE.parent))
import archive as data  # noqa: E402
import score  # noqa: E402
import study  # noqa: E402

N = 130392
K = (N + 19) // 20
NAMES = ("Soon", "ridge", "cart", "mixed")
MODES = ("revised", "delayed")


def require(ok, label):
    if not ok:
        raise ValueError(label)


def candidates(soon, k):
    # Any correction factor is strictly between .52 and 1.90. Even the
    # maximum cannot lift a discarded cell above k retained lower bounds.
    cut = np.partition(soon, len(soon) - k)[-k]
    return np.flatnonzero(soon >= 0.27 * cut)


def top(rate, k):
    """Boolean mask, preserving ascending cell ID on tied scores."""
    threshold = np.partition(rate, len(rate) - k)[-k]
    take = rate > threshold
    left = k - int(take.sum())
    take[np.flatnonzero(rate == threshold)[:left]] = True
    require(int(take.sum()) == k, "Coverage")
    return take


def full_control(rate, k, idx, take):
    # Independent full ordering, including all cells outside the shortlist.
    exact = np.argsort(-rate, kind="stable")[:k]
    require(np.array_equal(np.sort(exact), idx[take]), "Full order")


def record(y, captured):
    """Rows are occupied cells. Count multiplicity and first events separately."""
    hits = np.column_stack((captured.T @ y, captured.sum(axis=0)))
    better = captured[:, -1:] & ~captured[:, :-1]
    worse = ~captured[:, -1:] & captured[:, :-1]
    return np.vstack(
        (
            [y.sum(), len(y)],
            hits,
            np.column_stack((better.T @ y, better.sum(0))),
            np.column_stack((worse.T @ y, worse.sum(0))),
        )
    )


def build(start):
    require(start in range(2014, 2027, 2), "Study years")
    forecasts = []
    for s in range(2):
        fixed, rows, dyn = score.correction(1, start, s, "mixed")
        fixed = np.ascontiguousarray(fixed[:, :3].T)
        dyn = np.ascontiguousarray(dyn[:, :3].T)
        for array in (fixed, dyn):
            require(
                array.min() > 0.52 and array.max() < 1.90, "Correction outside bounds"
            )
        forecasts.append((fixed, rows, dyn))
    years = {}
    for j, (d, mu, _) in enumerate(data.grids(1, start, False)):
        t = d["t"]
        year = start + int(t >= data.daynum(start + 1))
        if year not in years:
            years[year] = [0, np.zeros((2, 11, 2), dtype=np.int64)]
        years[year][0] += 1
        obs = data.actual(d)
        require(
            d["n"] == obs.sum() and d["occupied"] == np.count_nonzero(obs), "Ledger"
        )
        occupied = np.flatnonzero(obs)
        y = obs[occupied].astype(np.int64)
        idx = candidates(mu, K)
        p = np.searchsorted(idx, occupied)
        matched = (p < len(idx)) & (idx[np.minimum(p, len(idx) - 1)] == occupied)
        rates = mu[idx]
        base = top(rates, K)
        if j == 0:
            full_control(mu, K, idx, base)
        taken = np.zeros((len(y), 4), dtype=bool)
        taken[matched, 0] = base[p[matched]]
        for s, (fixed, rows, dyn) in enumerate(forecasts):
            lo, hi = rows["day"].searchsorted([t, t + 1])
            cells = rows["cell"][lo:hi]
            require(np.array_equal(rows["mu"][lo:hi], mu[cells]), "Soon grids")
            require(np.array_equal(rows["n"][lo:hi], obs[cells]), "Dynamic labels")
            # Temporarily replace the dynamic cells in this issue only.
            for m, baseline in enumerate(fixed):
                original = baseline[cells]
                baseline[cells] = dyn[m, lo:hi]
                pick = top(rates * baseline[idx], K)
                if j == 0:
                    full_control(mu * baseline, K, idx, pick)
                taken[matched, m + 1] = pick[p[matched]]
                baseline[cells] = original
            years[year][1][s] += record(y, taken)
    require(
        sum(v[0] for v in years.values()) == len(data.ledger(1, start)), "Issue count"
    )
    print("checked", start, flush=True)
    return years


def summarize(days, counts):
    out = {
        "issues": days,
        "events": int(counts[0, 0, 0]),
        "occupied": int(counts[0, 0, 1]),
    }
    require(np.array_equal(counts[0, :2], counts[1, :2]), "Common baseline")
    for scenario, a in zip(MODES, counts, strict=True):
        results = {}
        for i, name in enumerate(NAMES):
            h, o = map(int, a[i + 1])
            entry = {
                "hit": h,
                "miss": out["events"] - h,
                "occupiedHit": o,
                "occupiedMiss": out["occupied"] - o,
            }
            if i < 3:
                gains = a[5 + i]
                losses = a[8 + i]
                require(
                    np.array_equal(gains - losses, a[4] - a[i + 1]),
                    "Paired differences",
                )
                entry["mixedOnly"], entry["thisOnly"] = int(gains[0]), int(losses[0])
                entry["mixedOnlyOccupied"], entry["thisOnlyOccupied"] = (
                    int(gains[1]),
                    int(losses[1]),
                )
            results[name] = entry
        out[scenario] = results
    return out


def main():
    digest = hashlib.sha256((HERE / "PLAN.md").read_bytes()).hexdigest()
    require(digest == (HERE / "PLAN.sha256").read_text().split()[0], "Supplement plan")
    require(study.check() == "mixed", "Locked method")
    require(data.N == N and K == 6520, "Grid")
    with ProcessPoolExecutor(max_workers=3) as pool:
        years = {
            k: v
            for result in pool.map(build, range(2014, 2027, 2))
            for k, v in result.items()
        }
    output = {
        "plan": digest,
        "grid": N,
        "selectedCells": K,
        "annual": {str(y): summarize(*v) for y, v in years.items()},
    }
    for phase, span in [("replay", range(2014, 2026)), ("extension", [2026])]:
        days = sum(years[y][0] for y in span)
        counts = sum(years[y][1] for y in span)
        result = summarize(days, counts)
        earlier = data.read(data.OLD / f"results/scores-{phase}-1.json")["Soon"]
        for k in ("hit", "miss", "occupiedHit", "occupiedMiss"):
            require(result["revised"]["Soon"][k] == earlier[k], "Earlier baseline")
        output[phase] = result
        print(phase, result)
    data.save(HERE / "capture.json", output)


if __name__ == "__main__":
    main()
