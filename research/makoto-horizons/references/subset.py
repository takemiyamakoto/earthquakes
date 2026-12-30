"""Three completed historical blocks comparable to the 2008–13 development replay."""

import json
import numpy as np

from census import (
    HERE,
    CACHE,
    ROOT,
    MODES,
    METHODS,
    N,
    check,
    close,
    digest,
    issue_days,
    record,
    split_scores,
)


def assemble(h, years):
    registered = json.loads((HERE / "inputs.json").read_bytes())
    target = ROOT / "research/reliability-next/results/dev.json"
    check(digest(target) == registered[str(target.relative_to(ROOT))], "reference")
    archive = json.loads(target.read_bytes())
    rows = []
    stats = []
    for year in years:
        p = CACHE / f"scores-{h}-{year}.npz"
        check(digest(p) == registered[str(p.relative_to(ROOT))], year)
        with np.load(p, allow_pickle=False) as d:
            np.testing.assert_array_equal(d["t"], issue_days(h, year))
            rows.append(d["raw"])
            stats.append(d["probs"])
    out = {}
    for idx, s in enumerate(MODES):
        a = np.concatenate(rows, axis=1)[idx]
        summary = np.concatenate(stats, axis=1)[idx].sum(0)
        population = a.sum(0)
        n = int(population[0])
        occupied = int(population[2])
        t, space = split_scores(a)
        reference = archive[s][str(h)]
        windows = [reference["windows"][str(y)] for y in years]
        check(sum(v["n"] for v in windows) == n, "events")
        baseline = float(population[3] - population[1])
        models = {"Soon": dict(gain=0.0, score=baseline, expected=float(population[1]))}
        for j, (code, name) in enumerate(METHODS.items()):
            g = float((t[:, j] + space[:, j]).sum() / n)
            close(g, sum(v[code] * v["n"] for v in windows) / n)
            models[name] = dict(
                gain=g,
                expected=float(population[4 + 3 * j]),
                score=baseline + n * g,
                totalGain=float(t[:, j].sum() / n),
                placementGain=float(space[:, j].sum() / n),
            )
        for name, r in zip(
            ("Soon", "ridge", "cart", "mix", "previousConversion"), summary, strict=True
        ):
            b = r[6:].reshape(10, 3)
            check(
                b[:, 0].sum() == N * len(a) and b[:, 2].sum() == occupied, "band totals"
            )
            metrics = dict(
                brier=float(1e6 * r[0] / (N * len(a))),
                log=float(r[1]),
                bandError=float(abs(b[:, 1] - b[:, 2]).sum() / occupied),
            )
            if name == "previousConversion":
                models["mix"][name] = metrics
            else:
                models[name].update(metrics)
        out[s] = dict(
            issues=len(a),
            events=n,
            occupied=occupied,
            cellIssues=N * len(a),
            models=models,
        )
    return out


if __name__ == "__main__":
    check(
        digest(HERE / "SUBSET.md") == (HERE / "SUBSET.sha256").read_text().split()[0],
        "plan",
    )
    blocks = {str(h): assemble(h, (2008, 2010, 2012)) for h in (1, 7, 30)}
    record(
        "development-2008.json",
        {s: {h: v[s] for h, v in blocks.items()} for s in MODES},
    )
