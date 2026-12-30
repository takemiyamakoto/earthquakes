"""Post hoc contribution from cells in the reference's high band."""

from report import bootstrap_histogram, pairs, CONTRASTS
from run import HERE, read, store, check
import numpy as np


def split(data, weights):
    """Logically partition the pooled Brier improvement in the fixed high mask."""
    brier = data[:, 0, 0] - data[:, 2, 0]
    high = data[:, 0, 5] - data[:, 2, 5]
    size = data[:, 0, 6::3].sum(1)
    raw = np.stack((high, brier - high), axis=1)
    return 1e6 * (weights @ raw) / (weights @ size)[:, None]


def main():
    source = read(HERE / "quarters.json")["blocks"]
    report = read(HERE / "results.json")
    results = {
        "status": "exploratory post hoc",
        "method": "delayed Deep monotone vs reference",
    }
    for phase in ("dev", "replay", "extension"):
        observed = report[phase]
        q = observed["quarters"]
        n = len(q)
        data = np.array([source[name]["delayed"] for name in q])
        weights = bootstrap_histogram(n)
        changes = pairs(data, weights)[:, 1, :]
        raw = split(data, np.ones((1, n)))[0]
        resampled = split(data, weights)
        check(
            np.allclose(resampled.sum(axis=1), changes[:, 0], atol=1.0e-10, rtol=0),
            "Reconciliation failed",
        )
        delta = observed["delayed"]["monotone"]["improvement"]["estimate"][
            "brierPerMillion"
        ]
        check(abs(raw.sum() - delta) < 1.0e-10, "Pooled score mismatch")
        results[phase] = {
            "nonPositiveDraws": dict(
                zip(CONTRASTS, (changes <= 0).sum(axis=0).tolist(), strict=True)
            ),
            "draws": len(weights),
            "brierPerMillion": {
                k: {
                    "estimate": float(raw[j]),
                    "range": np.quantile(resampled[:, j], [0.025, 0.975]).tolist(),
                }
                for j, k in enumerate(["referenceAtLeast50", "referenceBelow50"])
            },
            "fractionOfImprovementFromHigh": float(raw[0] / delta)
            if delta > 0
            else None,
        }
        print(phase, results[phase])
    store(HERE / "tail.json", results)


if __name__ == "__main__":
    main()
