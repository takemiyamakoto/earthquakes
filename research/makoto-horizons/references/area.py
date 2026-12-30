"""Top-area capture and count gain split using previously fitted models only."""

from concurrent.futures import ProcessPoolExecutor
import json
import os
import sys
from pathlib import Path

for var in (
    "VECLIB_MAXIMUM_THREADS",
    "OPENBLAS_NUM_THREADS",
    "MKL_NUM_THREADS",
    "OMP_NUM_THREADS",
):
    os.environ[var] = "1"

import numpy as np  # noqa: E402

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
from census import (  # noqa: E402
    N,
    PHASES,
    MODES,
    METHODS,
    ROOT,
    check,
    close,
    digest,
    record,
    issue_days,
)

sys.path.insert(0, str(ROOT / "research/reliability-next"))
import archive  # noqa: E402
import score  # noqa: E402
import study  # noqa: E402

K = (N + 19) // 20
NAMES = ("Soon", *METHODS.values())


def top(rates, k, verify=False):
    cut = np.partition(rates, -k)[-k]
    keep = rates > cut
    keep[np.flatnonzero(rates == cut)[: k - int(keep.sum())]] = True
    check(int(keep.sum()) == k, "selection count")
    if verify:
        order = np.argsort(-rates, kind="stable")[:k]
        np.testing.assert_array_equal(np.flatnonzero(keep), np.sort(order))
    return keep


def counts(y, selected, ref):
    return [
        y[selected].sum(),
        np.count_nonzero(y[selected]),
        y[selected & ~ref].sum(),
        y[ref & ~selected].sum(),
    ]


def run(key):
    h, year = key
    check(h in (7, 30) and year in (*PHASES["replay"], 2026), key)
    check(tuple(METHODS) == score.METHODS, "model order")
    fits = []
    for scenario in (0, 1):
        fixed, rows, dynamic = score.correction(h, year, scenario, "mixed")
        fits.append(
            (np.ascontiguousarray(fixed.T), rows, np.ascontiguousarray(dynamic.T))
        )
    metrics = np.zeros((2, len(NAMES), 6))
    times = issue_days(h, year)
    exposure = np.zeros(3, dtype=int)
    for j, (day, mu, _) in enumerate(archive.grids(h, year, False)):
        check(day["t"] == times[j], day["t"])
        y = archive.actual(day)
        check(np.all(mu > 0) and len(mu) == N, "Soon grid")
        ref = top(mu, K, j == 0)
        metrics[:, 0, :4] += counts(y, ref, ref)
        exposure += [1, day["n"], day["occupied"]]
        for s, (base, rows, dyn) in enumerate(fits):
            start, end = rows["day"].searchsorted([day["t"], day["t"] + 1])
            cells = rows["cell"][start:end]
            np.testing.assert_array_equal(y[cells], rows["n"][start:end])
            np.testing.assert_array_equal(mu[cells], rows["mu"][start:end])
            for i, static in enumerate(base, 1):
                ratio = static.copy()
                ratio[cells] = dyn[i - 1, start:end]
                rate = mu * ratio
                pick = top(rate, K, j == 0)
                g = y * np.log(ratio) + mu - rate
                metrics[s, i, :4] += counts(y, pick, ref)
                metrics[s, i, 4:] += [g[ref].sum(), g[~ref].sum()]
    check(exposure[0] == len(times), key)
    print("checked", h, year, flush=True)
    return exposure, metrics


def summarize(data, r):
    exposure = np.sum([v[0] for v in data], axis=0)
    metrics = np.sum([v[1] for v in data], axis=0)
    out = {}
    for s, scenario in enumerate(MODES):
        profile = r[scenario]
        check(
            tuple(exposure)
            == tuple(profile[k] for k in ("issues", "events", "occupied")),
            "denominator",
        )
        out[scenario] = {}
        e = profile["events"]
        for j, name in enumerate(NAMES):
            v = metrics[s, j]
            hit, occupied, gained, lost = map(int, v[:4])
            check(hit == metrics[s, 0, 0] + gained - lost, "paired hits")
            row = dict(
                hits=hit,
                misses=e - hit,
                occupiedHits=occupied,
                occupiedMisses=profile["occupied"] - occupied,
                gained=gained,
                lost=lost,
                inside=float(v[4] / e),
                outside=float(v[5] / e),
            )
            old = profile["models"][name]
            close(row["inside"] + row["outside"], old["gain"], 1e-8)
            if "misses" in old:
                for k in ("misses", "occupiedMisses"):
                    check(row[k] == old[k], (name, k, row[k], old[k]))
            out[scenario][name] = row
    return out


if __name__ == "__main__":
    check(
        digest(HERE / "CAPTURE.md") == (HERE / "CAPTURE.sha256").read_text().split()[0],
        "changed plan",
    )
    study.check()
    check(N == archive.N and K == 6520, "grid")
    records = json.loads((HERE / "references.json").read_bytes())
    out = {"grid": N, "selected": K}
    with ProcessPoolExecutor(2) as pool:
        for phase in ("replay", "extension"):
            out[phase] = {}
            for h in (7, 30):
                data = list(pool.map(run, [(h, y) for y in PHASES[phase]]))
                out[phase][str(h)] = summarize(
                    data, {s: records[phase][s][str(h)] for s in MODES}
                )
    record("area.json", out)
