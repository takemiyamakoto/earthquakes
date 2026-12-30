"""Descriptive paired ranges on groups defined by the earlier probabilities."""

from curve import digest, HERE, NAMES, MODES, check, read, save
from assess import grouped, samples, yearly
import numpy as np

GROUPS = {"rare": slice(0, 3), "middle": slice(3, 9), "high": slice(9, 10)}


def collapse(raw, region):
    table = grouped(raw)
    overall = table[:, :, [0, 2]].sum(1)
    part = table[:, region].sum(1)
    return np.column_stack([overall, part[:, [0, 2, 1, 3, 5, 6]]])


def effect(v):
    cells, z, n, actual, a, c, sse, ll = v.T
    check(np.all((cells > 0) & (z > 0)), "empty overall denominator")
    gap = np.full(n.shape, np.nan)
    np.divide(100 * (np.abs(a - actual) - np.abs(c - actual)), n, out=gap, where=n > 0)
    return np.column_stack([1e6 * sse / cells, ll / z, gap])


def ranges(row, weights):
    delta = effect(weights @ row)
    omit = np.isnan(delta[:, 2])
    intervals = np.quantile(delta[:, :2], [0.025, 0.975], axis=0).T.tolist()
    intervals.append(
        None if np.all(omit) else np.quantile(delta[~omit, 2], [0.025, 0.975]).tolist()
    )
    return dict(intervals=intervals, noMembers=int(omit.sum()))


def summary(raw, mixes, expected):
    result = {}
    for name, region in GROUPS.items():
        row = collapse(raw, region)
        whole = row.sum(0, keepdims=True)
        point = effect(whole)[0]
        n, z, a, c = whole[0, 2:6]
        if name in expected:
            ctrl = expected[name]
            np.testing.assert_allclose(
                [n, z, a, c],
                [ctrl[k] for k in ("cells", "occupied", "original", "curve")],
                atol=1e-8,
                rtol=0,
            )
        fields = dict(
            cells=int(n),
            occupied=int(z),
            original=a,
            curve=c,
            gain=[float(k) if np.isfinite(k) else None for k in point],
        )
        if mixes:
            fields["year"] = ranges(row, mixes[0])
            fields["block"] = ranges(row, mixes[1])
        result[name] = fields
    np.testing.assert_allclose(
        np.sum([r["gain"][:2] for r in result.values()], axis=0),
        expected["gain"][:2],
        atol=1e-9,
        rtol=0,
    )
    return result


def run():
    plan = digest(HERE / "TAILS.md")
    check(plan == (HERE / "TAILS.sha256").read_text().split()[0], "supplementary plan")
    out = dict(
        plan=plan, metrics=["brierPerMillion", "logPerOccupied", "absoluteGapPoints"]
    )
    weights = samples()
    for phase in ("replay", "extension"):
        primary = read(f"{phase}-scores.json")["results"]
        out[phase] = {}
        for h in ("1", "7", "30"):
            raw, _ = yearly(phase, h)
            record = {}
            for s, mode in enumerate(MODES):
                record[mode] = {}
                for j, name in enumerate(NAMES):
                    record[mode][name] = summary(
                        raw[:, s, j],
                        weights if phase == "replay" else None,
                        primary[h][mode][name],
                    )
            check(
                record["revised"]["Soon"] == record["delayed"]["Soon"], "repeated Soon"
            )
            out[phase][h] = record
    save("tails.json", out)
    print("All rare, middle and high contributions reproduced pooled proper scores.")


if __name__ == "__main__":
    run()
