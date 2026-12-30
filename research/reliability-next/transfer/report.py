"""Paired score contrasts for the single daily transfer candidate."""

from basis import NAMES, SCENARIOS, CONTROL, np, require


def interval(table, indices):
    """Take paired sums first, normalize by resampled events last."""
    sample = table[indices].sum(axis=1)
    require(np.all(sample[:, 0] > 0), "No resampled events")
    return sample[:, 1:] / sample[:, :1]


def resample(rows, windows=False):
    n = len(rows)
    if windows:
        require(n in (5, 6), "Unexpected window count")
        draw = np.indices((n,) * n, dtype=np.int16).reshape(n, -1).T
        v = interval(rows, draw)
    else:
        rng = np.random.default_rng(3)
        # Multinomial frequencies are equivalent to drawing n blocks
        # uniformly with replacement, and never resample individual events.
        batches = []
        for _ in range(100):
            freq = rng.multinomial(n, np.full(n, 1 / n), size=100)
            sums = freq @ rows
            require(np.all(sums[:, 0] > 0), "No events in paired sample")
            batches.append(sums[:, 1:] / sums[:, :1])
        v = np.vstack(batches)
    return np.quantile(v, [0.025, 0.975], axis=0, method="inverted_cdf").T.tolist()


def differences(table):
    return np.column_stack((table[:, 0], table[:, 1:2] - table[:, 1:]))


def summarize(phase, blocks):
    result = dict(period=phase, chosen="transfer", status="exploratory")
    for mode in SCENARIOS:
        regions = np.stack([np.array(b[mode]["regions"]) for b in blocks])
        totals = regions.sum(axis=1)
        all_totals = totals.sum(axis=0)
        n = int(all_totals[0])
        gains = dict(zip(NAMES, (all_totals[1:] / n).tolist(), strict=True))
        spatial = resample(differences(np.vstack(regions)))
        temporal = resample(
            differences(
                totals if len(blocks) > 1 else np.array(blocks[0][mode]["weeks"])
            ),
            windows=len(blocks) > 1,
        )
        compare = {}
        for j, name in enumerate(NAMES):
            if name == "transfer":
                continue
            compare[name] = dict(
                gain=gains["transfer"] - gains[name],
                geographic=spatial[j],
                time=temporal[j],
                positiveBlocks=int((totals[:, 1] > totals[:, j + 1]).sum()),
            )
        primary = all(
            compare[k]["geographic"][0] > 0 and compare[k]["time"][0] > 0
            for k in CONTROL
        )
        result[mode] = dict(
            events=n,
            blocks=len(blocks),
            gains=gains,
            transferMinus=compare,
            meetsReplayCriteria=(primary and gains["transfer"] >= 0.005)
            if phase == "replay"
            else None,
            allPointGainsPositive=all(compare[k]["gain"] > 0 for k in CONTROL),
        )
    if phase == "replay":
        result["passes"] = all(result[k]["meetsReplayCriteria"] for k in SCENARIOS)
    if phase == "extension":
        result["replicationPointSigns"] = all(
            result[k]["allPointGainsPositive"] for k in SCENARIOS
        )
    return result
