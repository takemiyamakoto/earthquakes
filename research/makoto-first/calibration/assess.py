"""Score the compact calibration records and invert the paired assessments."""

from itertools import product
import sys
import numpy as np

from curve import NAMES, MODES, STARTS, GRID, F, EDGES, check, fit, read, save


def grouped(raw):
    return raw[..., 8:].reshape((*raw.shape[:-1], 10, 13))


def rates(raw):
    g = grouped(raw)
    n = g[..., 0].sum(-1)
    occupied = g[..., 2].sum(-1)
    check(np.all((n > 0) & (occupied > 0)), "empty denominator")

    def one(offset, j):
        l1 = np.abs(g[..., j + 1] - g[..., j + 2]).sum(-1)
        return np.stack(
            [
                1e6 * raw[..., offset] / n,
                raw[..., offset + 1] / occupied,
                l1 / occupied,
            ],
            axis=-1,
        )

    return one(1, 0), one(3, 7), one(5, 10)


def improved(raw):
    old, new, _ = rates(raw)
    return (old - new) * np.array([1, -1, 1])


def samples():
    # One set of weights shared by all reporting modes, models and spans.
    y = np.random.default_rng(1701).integers(12, size=(20000, 12))
    blocks = np.asarray(list(product(range(6), repeat=6)))

    def composition(sequence):
        return np.column_stack(
            [(sequence == j).sum(1) for j in range(sequence.shape[1])]
        ).astype(float)

    return composition(y), np.repeat(composition(blocks), 2, axis=1)


def ranges(raw, mix):
    def interval(weights):
        # Process in small batches to avoid storing hundreds of MB of totals.
        change = np.vstack(
            [
                improved(weights[i : i + 2048] @ raw)
                for i in range(0, len(weights), 2048)
            ]
        )
        return np.quantile(change, [0.025, 0.975], axis=0).T.tolist()

    return [interval(m) for m in mix]


def fixed(total, rows):
    group = grouped(total)[rows].sum(0)
    n, a, z, b, prior, sse, ll = group[:7]
    return dict(
        cells=int(n),
        occupied=int(z),
        original=float(a),
        curve=float(b),
        prior=float(prior),
        brierSaved=float(sse),
        logGain=float(ll),
    )


def summarize(raw, mix):
    total = raw.sum(0)
    old, new, prior = rates(total)
    yearly = improved(raw)
    g = grouped(total)
    score = dict(
        original=old.tolist(),
        curve=new.tolist(),
        prior=prior.tolist(),
        gain=improved(total).tolist(),
        wins=(yearly > 0).sum(0).tolist(),
        expectedCount=total[0],
        capped=int(total[7]),
        expectedOccupied=g[:, [1, 3, 4]].sum(0).tolist(),
        rare=fixed(total, slice(0, 3)),
        high=fixed(total, slice(9, 10)),
        newHigh=g[9, 7:10].tolist(),
    )
    if mix is not None:
        year, block = ranges(raw, mix)
        score.update(year=year, block=block)
    return score


def verdict(r, e):
    return bool(
        all(r[key][metric][0] > 0 for key in ("year", "block") for metric in (0, 1))
        and r["wins"][0] >= 8
        and r["gain"][2] > 0
        and min(e["gain"]) > 0
    )


def decision(summaries, replay):
    passed = {}
    for h in ("1", "7", "30"):
        passed[h] = {}
        for k in NAMES:
            ok = [verdict(replay[h][s][k], summaries[h][s][k]) for s in MODES]
            passed[h][k] = all(ok)
    return passed


def yearly(phase, h):
    hist = {}
    years = []
    for part in STARTS:
        from_tape = read(f"{part}.json")[h]
        for y in STARTS[part]:
            record = from_tape[str(y)]
            np.testing.assert_array_equal(record["beta"], fit(hist, y))
            hist[y] = np.array(record["stats"])
            if part == phase:
                annual = record["annual"]
                check(
                    list(annual) == [str(k) for k in range(y, min(2027, y + 2))],
                    "annual order",
                )
                years.extend(annual.values())
        if part == phase:
            break
    raw = np.array([t["totals"] for t in years])
    check(raw.shape == (len(years), 2, len(NAMES), F), "raw shape")
    np.testing.assert_array_equal(raw[:, 0, 0], raw[:, 1, 0])
    for j, key in ((0, "issues"), (2, "occupied")):
        target = np.array([row[key] for row in years])[:, None, None] * (
            GRID if j == 0 else 1
        )
        for m in (0, 7, 10):
            check((grouped(raw)[..., m + j].sum(-1) == target).all(), "denominator")
    for j, a, b in ((5, 1, 3), (6, 4, 2)):
        np.testing.assert_allclose(
            grouped(raw)[..., j].sum(-1), raw[..., a] - raw[..., b], atol=1e-7, rtol=0
        )
    return raw, {
        k: sum(row[k] for row in years) for k in ("issues", "events", "occupied")
    }


def summarize_phase(phase):
    check(phase in STARTS, "phase")
    mix = samples() if phase == "replay" else None
    all_rows = {}
    for h in ("1", "7", "30"):
        raw, results = yearly(phase, h)
        for i, mode in enumerate(MODES):
            results[mode] = {
                name: summarize(raw[:, i, j], mix) for j, name in enumerate(NAMES)
            }
        check(results[MODES[0]]["Soon"] == results[MODES[1]]["Soon"], "Soon changed")
        all_rows[h] = results
    return dict(
        phase=phase,
        metrics=["BrierPerMillion", "logPerOccupied", "bandError"],
        edges=EDGES.tolist(),
        results=all_rows,
    )


if __name__ == "__main__":
    phase = sys.argv[1]
    assessment = summarize_phase(phase)
    if phase == "extension":
        assessment["pass"] = decision(
            assessment["results"], read("replay-scores.json")["results"]
        )
    save(f"{phase}-scores.json", assessment)
    for h, t in assessment["results"].items():
        for s in MODES:
            print(h, s, "Makoto", t[s]["makoto"]["gain"])
