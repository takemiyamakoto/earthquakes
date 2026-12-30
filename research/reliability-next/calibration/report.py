"""Reconcile all raw daily grids with their release and compute paired ranges."""

from run import (
    HERE,
    CACHE,
    ARCHIVE,
    STREAMS,
    METHODS,
    YEARS,
    check,
    digest,
    fit,
    read,
    store,
)
import numpy as np

CONTRASTS = ("brierPerMillion", "logPerOccupied", "bandError")
EDGES = [0.0, 1e-6, 1e-5, 1e-4, 1e-3, 0.01, 0.05, 0.10, 0.25, 0.50, 1.0]
DRAWS = 20000


def losses(rows):
    """One or more score summaries, final axis equals raw statistics."""
    cells = rows[..., 6::3].sum(axis=-1)
    occupied = rows[..., 8::3].sum(axis=-1)
    err = np.abs(rows[..., 7::3] - rows[..., 8::3]).sum(axis=-1)
    return np.stack(
        [rows[..., 0] * 1e6 / cells, -rows[..., 1] / occupied, err / occupied], axis=-1
    )


def stats(x):
    metrics = losses(x)
    n = x[2]
    return dict(
        brierPerMillion=float(metrics[0]),
        logTotal=float(x[1]),
        bandError=float(metrics[2]),
        bands=[
            dict(cells=int(c), expectedOccupied=float(a), occupied=int(o))
            for c, a, o in x[6:].reshape(-1, 3)
        ],
        fixedHigh=dict(
            cells=int(n),
            occupied=int(x[4]),
            forecast=float(x[3] / n) if n else None,
            observed=float(x[4] / n) if n else None,
            brier=float(x[5] / n) if n else None,
        ),
    )


def calendar(data, names):
    years = sorted({s[:4] for s in names})
    labels = np.array([s[:4] for s in names])
    return np.stack([data[labels == y].sum(0) for y in years]), years


def pairs(data, selector):
    """All contrasts share identical rows in the denominator."""
    # Repeated matrix products are cheap if each calendar draw is a histogram.
    values = (selector @ data.reshape(len(data), -1)).reshape(
        (len(selector),) + data.shape[1:]
    )
    all_losses = losses(values)
    return all_losses[:, 0:1] - all_losses[:, 1:]


def interval(draws):
    return {
        k: np.quantile(draws[:, i], [0.025, 0.975]).tolist()
        for i, k in enumerate(CONTRASTS)
    }


def bootstrap_histogram(n):
    d = np.random.default_rng(3).integers(n, size=(DRAWS, n))
    m = np.zeros((DRAWS, n))
    np.add.at(m, (np.arange(DRAWS)[:, None], d), 1)
    return m


def high_summary(data, draws):
    # Same set of high-probability cells as the reference in every arm.
    # Conditioning on a nonempty group is explicit when a resample is empty.
    selected = (draws @ data[:, :, 2:6].reshape(len(data), -1)).reshape(
        len(draws), -1, 4
    )
    live = selected[:, 0, 0] > 0
    valid = selected[live]
    n = valid[:, :, 0]
    absolute = np.abs(valid[:, :, 1] - valid[:, :, 2]) / n
    brier = valid[:, :, 3] / n
    out = []
    for j in range(1, data.shape[1]):
        gaps = absolute[:, 0] - absolute[:, j]
        losses = brier[:, 0] - brier[:, j]
        out.append(
            dict(
                usable=int(live.sum()),
                gapReduction=np.quantile(gaps, [0.025, 0.975]).tolist()
                if len(gaps)
                else None,
                brierReduction=np.quantile(losses, [0.025, 0.975]).tolist()
                if len(losses)
                else None,
            )
        )
    return out


def comparison(data, names):
    totals = data.sum(axis=0)
    annual, years = calendar(data, names)
    point = losses(totals)[0] - losses(totals)[1:]
    draws = bootstrap_histogram(len(data))
    quarter = pairs(data, draws)
    high = high_summary(data, draws)
    omit = pairs(data, 1.0 - np.eye(len(data)))
    yearly = pairs(annual, np.eye(len(annual)))
    yearly_draws = (
        pairs(annual, bootstrap_histogram(len(annual))) if len(annual) > 1 else None
    )
    methods = METHODS[: len(totals)]
    out = {name: stats(total) for name, total in zip(methods, totals, strict=True)}
    for j, method in enumerate(methods[1:]):
        out[method]["improvement"] = {
            "fixedHighQuarters": high[j],
            "estimate": dict(zip(CONTRASTS, point[j].tolist(), strict=True)),
            "quarters": interval(quarter[:, j, :]),
            "years": interval(yearly_draws[:, j, :])
            if yearly_draws is not None
            else None,
            "positiveYears": dict(
                zip(CONTRASTS, (yearly[:, j, :] > 0).sum(0).tolist(), strict=True)
            ),
            "omittingQuarter": {
                key: [float(omit[:, j, k].min()), float(omit[:, j, k].max())]
                for k, key in enumerate(CONTRASTS)
            },
            "byYear": {
                name: dict(zip(CONTRASTS, row.tolist(), strict=True))
                for name, row in zip(years, yearly[:, j, :], strict=True)
            },
        }
    return out


def period(phase, blocks):
    rows = {name: r for d in blocks for name, r in d["blocks"].items()}
    names = sorted(rows)
    earlier = read(ARCHIVE / f"results/scores-{phase}-1.json")
    counts = earlier["Soon"]["counts"]
    n = sum(r["events"] for r in rows.values())
    check(n == counts["events"], "Event count")
    out = dict(
        quarters=names,
        events=n,
        cellIssues=counts["cells"],
        occupied=n - counts["repeats"],
    )
    for key, baseline in zip(STREAMS, ["Soon", "forecast", "forecast"], strict=True):
        data = np.array([rows[name][key] for name in names])
        check(
            np.all(data[:, :, 6::3].sum((0, 2)) == out["cellIssues"]), "Missing cells"
        )
        check(
            np.all(data[:, :, 8::3].sum((0, 2)) == out["occupied"]), "Missing occupied"
        )
        # The fixed high band uses reference membership, independent of recalibration.
        check(
            np.all(data[:, :, 2] == data[:, 0:1, -3])
            and np.all(data[:, :, 4] == data[:, 0:1, -1]),
            "Fixed-band mismatch",
        )
        summary = comparison(data, names)
        raw = summary["reference"]
        original = earlier[baseline]
        brier = earlier["delayedBrier"] if key == "delayed" else original["brier"]
        error = abs(brier * 1e6 - raw["brierPerMillion"])
        check(error < 1e-6, f"Brier mismatch {key} {error}")
        total = sum(sum(d["training"][key]["exposure"]) for d in blocks)
        if key != "delayed":
            check(abs(total - original["counts"]["expected"]) < 1e-4, "Expected count")
            check(abs(raw["bandError"] - original["calibration"]) < 1e-8, "Calibration")
            for b, old in zip(raw["bands"], original["bands"], strict=True):
                check(
                    b["cells"] == old["cells"] and b["occupied"] == old["occupied"],
                    "Band members",
                )
                check(
                    abs(b["expectedOccupied"] - old["expected"]) < 1e-4, "Band totals"
                )
        out[key] = dict(
            expectedCount=total, referenceBrierErrorPerMillion=error, **summary
        )
    return out


def verify(results):
    engine = {
        p: digest(HERE / p) for p in ["run.py", "score.cc", "PLAN.md", "inputs.json"]
    }
    for j, (row, year) in enumerate(zip(results, YEARS, strict=True)):
        check(
            row["engine"] == engine and row["year"] == year, "Engine or period differs"
        )
        for k in STREAMS:
            slopes = fit(year, [r["training"][k] for r in results[:j]])
            check(
                np.allclose(slopes, row["slopes"][k], atol=1e-9, rtol=0),
                "Future leakage",
            )
            check(
                np.all(np.diff(slopes) <= 0)
                and slopes[0] <= 1.0
                and slopes[-1] >= 0.005,
                "Not monotone",
            )


def main():
    results = [read(CACHE / f"{year}.json") for year in YEARS]
    verify(results)
    fits = [
        {k: v for k, v in r.items() if k in ("year", "q", "slopes")} for r in results
    ]
    full = dict(status="exploratory", edges=EDGES, draws=DRAWS, seed=3, fits=fits)
    for phase, section in (
        ("dev", results[:5]),
        ("replay", results[5:11]),
        ("extension", results[11:]),
    ):
        full[phase] = period(phase, section)
        print(
            phase,
            "monotone delayed",
            full[phase]["delayed"]["monotone"]["improvement"]["estimate"],
        )
    main = full["replay"]["delayed"]["monotone"]["improvement"]
    extension = full["extension"]["delayed"]["monotone"]["improvement"]
    full["decision"] = {
        "main": all(v > 0 for v in main["estimate"].values())
        and all(main["quarters"][k][0] > 0 for k in CONTRASTS[:2]),
        "extensionSameDirection": all(v > 0 for v in extension["estimate"].values()),
    }
    print(full["decision"])
    store(HERE / "results.json", full)
    # Preserve all quarter summaries for an independent paired bootstrap.
    store(
        HERE / "quarters.json",
        {
            "order": [
                "Brier sum",
                "Bernoulli log score",
                "fixed high size",
                "fixed high expected occupied",
                "fixed high occupied",
                "fixed high Brier sum",
                "then [cells, expected occupied, occupied] x10",
            ],
            "methods": list(METHODS),
            "blocks": {k: v for b in results for k, v in b["blocks"].items()},
        },
    )


if __name__ == "__main__":
    main()
