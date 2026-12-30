"""Post hoc daily delayed-report comparison. No fit or selection is performed."""

import argparse
from concurrent.futures import ThreadPoolExecutor
import json
import os

# Use a single numerical library thread inside each of three workers.
os.environ["OPENBLAS_NUM_THREADS"] = "1"
os.environ["OMP_NUM_THREADS"] = "1"
os.environ["MKL_NUM_THREADS"] = "1"
os.environ["VECLIB_MAXIMUM_THREADS"] = "1"

import numpy as np

import independent as audit
import study

MODELS = ("deep", "ridge", "cart")
OUTPUT = audit.RESULTS / "delays.json"


def table(year, name):
    path = audit.CACHE / f"{name}-1-{year}.bin"
    audit.require(path.stat().st_size % audit.ROW.itemsize == 0, "Partial table")
    return np.memmap(path, mode="r", dtype=audit.ROW)


def changes(model, rows):
    # Batch to keep the memory footprint small for several simultaneous blocks.
    out = {name: np.empty(len(rows)) for name in MODELS}
    for i in range(0, len(rows), 65536):
        section = slice(i, i + 65536)
        d = audit.predict(model, rows["x"][section])
        for name in MODELS:
            out[name][section] = d[name]
    return out


def gated(rows, days, key):
    ids = rows["day"].astype(np.int64) * audit.N + rows["cell"]
    audit.require(np.all(ids[1:] > ids[:-1]), "Unsorted issue or duplicate cell")
    audit.require(
        np.max(rows["cell"]) < audit.N and np.all(rows["mu"] > 0), "Invalid exposure"
    )
    t, n = np.unique(rows["day"], return_counts=True)
    audit.require(
        dict(zip(t, n, strict=True)) == {d["t"]: d[key] for d in days if d[key]},
        "Wrong issue mask",
    )
    return ids


def block(year):
    audit.require(year in range(2014, 2027, 2), "Outside replay")
    model = audit.RESULTS / f"models/1/{year}"
    ledger = study.read(audit.SHOWCASE / f"ledger-1-{year}.json")
    events = sum(d["n"] for d in ledger)
    archived = study.read(audit.RESULTS / f"gains-1-{year}.json")
    audit.require(archived["events"] == events, "Different targets")
    background = table(year, "background")
    audit.require(
        np.array_equal(background["cell"], np.arange(audit.N)), "Wrong cell order"
    )
    outside = changes(study.read(model / "background.json"), background)
    fitted = study.read(model / "active.json")
    active, delayed = [table(year, key) for key in ("active", "delayed")]
    first = gated(active, ledger, "modeled")
    second = gated(delayed, ledger, "delayed")
    _, i, j = np.intersect1d(first, second, assume_unique=True, return_indices=True)
    for field in ("mu", "y"):
        audit.require(
            np.array_equal(active[field][i], delayed[field][j]), "Changed common rows"
        )
    audit.require(
        events == int(background["y"].sum() + active["y"].sum()), "Population mismatch"
    )
    for field in ("y", "mu"):
        # Independently recover the outside aggregates at each cell under
        # the new mask. Any double subtraction could make these negative.
        def grouped(rows):
            return np.bincount(rows["cell"], weights=rows[field], minlength=audit.N)

        rest = background[field] + grouped(active) - grouped(delayed)
        audit.require(float(rest.min()) >= -1e-9, "Negative outside count")
        if field == "y":
            audit.require(
                int(rest.sum()) + int(delayed[field].sum()) == events, "Lost events"
            )
    result = dict(
        start=year,
        issues=len(ledger),
        events=events,
        dropped=len(first) - len(i),
        added=len(second) - len(j),
    )
    original = {}
    for mode, rows in (("ordinary", active), ("delayed", delayed)):
        adjustment = changes(fitted, rows)
        inside = int(rows["y"].sum())
        scores = {}
        for name in MODELS:
            recent = audit.score(rows, adjustment[name])
            # Restore every ordinary active cell at its own background multiplier.
            if mode == "ordinary":
                original[name] = audit.score(background, outside[name]) + audit.score(
                    rows, outside[name][rows["cell"]]
                )
            other = original[name] - audit.score(rows, outside[name][rows["cell"]])
            total = recent + other
            if mode == "ordinary":
                for label, value in (
                    ("active-", recent),
                    ("background-", other),
                    ("", total),
                ):
                    audit.require(
                        abs(archived["gains"][label + name] - value) < 1e-7,
                        "Original gain mismatch",
                    )
            scores[name] = dict(active=recent, outside=other, total=total)
        result[mode] = dict(
            activeRows=len(rows),
            activeEvents=inside,
            natsVsSoon=scores,
            deepMinus={
                name: (scores["deep"]["total"] - scores[name]["total"]) / events
                for name in MODELS[1:]
            },
        )
    return result


def stability(gains, n):
    if len(n) == 1:
        return None
    # All 6^6 ordered paired bootstrap draws. Recompute the event denominator.
    draws = np.indices((len(n),) * len(n), dtype=np.int16).reshape(len(n), -1)
    ratios = gains[draws].sum(axis=0) / n[draws].sum(axis=0)
    omit = (gains.sum() - gains) / (n.sum() - n)
    return dict(
        positive=int((gains > 0).sum()),
        blocks=len(n),
        leaveOneOut=omit.tolist(),
        pairedBlockRange=np.quantile(
            ratios, [0.025, 0.975], method="inverted_cdf"
        ).tolist(),
    )


def summarize(phase, blocks):
    published = study.read(audit.RESULTS / f"scores-{phase}-1.json")
    n = np.array([b["events"] for b in blocks])
    events = int(n.sum())
    audit.require(
        published["chosen"] == "deep"
        and published["Soon"]["counts"]["events"] == events,
        "Wrong comparison",
    )
    output = dict(events=events, blocks=blocks)
    for mode in ("ordinary", "delayed"):
        inside = sum(b[mode]["activeEvents"] for b in blocks)
        values = {
            m: np.array(
                [
                    [
                        b[mode]["natsVsSoon"][m][k]
                        for k in ("active", "outside", "total")
                    ]
                    for b in blocks
                ]
            )
            for m in MODELS
        }
        gains = {m: float(rows[:, 2].sum() / events) for m, rows in values.items()}
        target = published["gains"]["deep" if mode == "ordinary" else "deep-delayed"][
            "gain"
        ]
        error = abs(gains["deep"] - target)
        audit.require(error < 1e-10, f"Disagreement with Rust of {error} nats/event")
        contrasts = {}
        for m in MODELS[1:]:
            pair = values["deep"] - values[m]
            a, b, t = pair.sum(axis=0)
            audit.require(abs(a + b - t) < 1e-9, "Component sum")
            contrasts[m] = dict(
                gain=t / events,
                activeContribution=a / events,
                outsideContribution=b / events,
                activePerActiveEvent=a / inside,
                outsidePerOutsideEvent=b / (events - inside),
                stability=stability(pair[:, 2], n),
            )
        output[mode] = dict(
            activeEvents=inside,
            outsideEvents=events - inside,
            gainsVsSoon=gains,
            deepMinus=contrasts,
            publishedDeep=target,
            absoluteError=error,
        )
    return output


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--record", action="store_true")
    args = parser.parse_args()
    study.seal()
    result = {
        "status": "post hoc daily sensitivity at fixed Soon, in nats/event unless marked natsVsSoon"
    }
    with ThreadPoolExecutor(max_workers=3) as pool:
        for phase in ("replay", "extension"):
            data = summarize(phase, list(pool.map(block, audit.PHASES[phase])))
            result[phase] = data
            print(
                phase,
                json.dumps({k: v for k, v in data.items() if k != "blocks"}, indent=2),
                flush=True,
            )
    if args.record:
        study.put(OUTPUT, result)
    else:
        audit.compare(result, study.read(OUTPUT))


if __name__ == "__main__":
    main()
