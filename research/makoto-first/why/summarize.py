"""Aggregate the issue ledgers and identify declared influences without changing a fit."""

import numpy as np
from evaluate import (
    ARCHIVE,
    CACHE,
    HERE,
    NODES,
    REFERENCES,
    YEARS,
    a,
    c,
    day,
    path,
    verify,
)

PHASES = {"replay": YEARS[:-1], "extension": YEARS[-1:]}
STRATA = (
    "fixed",
    "dynamic",
    "below0.001",
    "0.001to0.01",
    "0.01to0.1",
    "0.1to1",
    "atLeast1",
)
COLUMNS = (
    "cellIssues",
    "events",
    "occupied",
    "gain",
    "firstLog",
    "repeatLog",
    "exposure",
    "binary",
    "conditional",
    "refExpected",
    "makotoExpected",
    "refOccupied",
    "makotoOccupied",
)
ISSUE_FIELDS = (
    "gain",
    "firstLog",
    "repeatLog",
    "exposure",
    "world",
    "placement",
    "binary",
    "brierReduction",
    "conditional",
)
TOTAL_KEYS = ("events", "occupied", "extra")
INDICES = (1, 2, 3, 0, 39, -1, 5, 4, 38)


def read_phase(phase):
    folds = []
    for year in PHASES[phase]:
        with np.load(path(year)) as obj:
            m = dict(obj)
        assert m["t"][0] == a.daynum(year)
        folds.append(m)
    data = {
        key: np.concatenate(
            [u[key] for u in folds], axis=0 if key in ("t", "labels") else 1
        )
        for key in folds[0]
        if key != "worst"
    }
    data["maxLedgerError"] = float(max(f["worst"] for f in folds))
    return data


def differences(new, old):
    x = new - old
    values = x[:, list(INDICES)].copy()
    values[:, 3] *= -1
    values[:, 5] = values[:, 0] - values[:, 4]
    values[:, 7] *= -1
    np.testing.assert_allclose(values[:, 1:4].sum(1), values[:, 0], atol=1e-7, rtol=0)
    return values


def summarize(rows):
    return dict(zip(ISSUE_FIELDS, rows.sum(0).tolist(), strict=True))


def weights(n):
    rng = np.random.default_rng(3)
    counts = rng.integers(n, size=(20000, n))
    return (
        np.bincount(
            (counts + np.arange(20000)[:, None] * n).ravel(), minlength=20000 * n
        )
        .reshape(20000, n)
        .astype(float)
    )


def ranges(values, labels, draw):
    events = labels[:, 0]
    occupied = labels[:, 1]
    counts = draw @ events
    z = draw @ occupied
    assert min(counts) > 0 and min(z) > 0
    score = draw @ values
    score[:, :6] /= counts[:, None]
    score[:, 6] /= z
    score[:, 7] *= 1e6 / (a.N * len(labels))
    score[:, 8] /= z
    return dict(
        zip(
            ISSUE_FIELDS,
            np.quantile(score, [0.025, 0.975], axis=0).T.tolist(),
            strict=True,
        )
    )


def node(row, labels):
    total = row.sum(0)
    bands = total[8:38].reshape(10, 3)
    return dict(
        expected=float(total[0]),
        expectedOccupied=float(bands[:, 1].sum()),
        countScore=float(labels[:, 3].sum() + total[1]),
        binary=float(total[5]),
        brier=float(1.0e6 * total[4] / bands[:, 0].sum()),
        conditional=float(total[38]),
        bands=bands.tolist(),
        error=float(abs(bands[:, 1] - bands[:, 2]).sum() / bands[:, 2].sum()),
    )


def check(summary, ref):
    maximum = 0.0
    assert (
        summary["issues"] == ref["issues"]
        and summary["events"] == ref["events"]
        and summary["occupied"] == ref["occupied"]
    )
    for k, name in ARCHIVE.items():
        s = summary["models"][NODES[k]]
        r = ref["methods"][name]
        for key, target in (
            ("countScore", "score"),
            ("binary", "log"),
            ("expected", "expected"),
            ("expectedOccupied", "expectedOccupied"),
            ("brier", "brier"),
            ("bands", "bands"),
            ("error", "error"),
        ):
            maximum = max(
                maximum,
                float(np.max(np.abs(np.asarray(s[key]) - np.asarray(r[target])))),
            )
    assert maximum < 1.0e-7, maximum
    return maximum


def omit(gain, n, contribution, events):
    assert n > events
    return float((gain - contribution) / (n - events))


def extreme(t, labels, diff, region, examples):
    n = labels[:, 0].sum()
    g = diff[:, 0].sum()
    assert len(examples) == len(t)
    assert np.max(abs(region[:, :, 1].sum(1) - diff[:, 0])) < 1.0e-7
    rr = region.sum(0)
    result = {}
    for q, (key, func) in enumerate((("worst", np.argmin), ("best", np.argmax))):
        ix = int(func([r["cases"][q]["change"] for r in examples]))
        record = dict(examples[ix]["cases"][q])
        near = record["nearby"]
        record.update(
            issue=day(t[ix]),
            withoutCell=omit(g, n, record["change"], record["n"]),
            withoutNeighborhood=omit(g, n, near["change"], near["events"]),
        )
        j = int(func(diff[:, 0]))
        issue = dict(
            issue=day(t[j]),
            events=int(labels[j, 0]),
            change=float(diff[j, 0]),
            omit=omit(g, n, diff[j, 0], labels[j, 0]),
        )
        d, r = np.unravel_index(int(func(region[:, :, 1])), region.shape[:2])
        total = region[d, r]
        region_issue = dict(
            issue=day(t[d]),
            region=int(r),
            events=int(total[0]),
            change=float(total[1]),
            omit=omit(g, n, total[1], total[0]),
        )
        r = int(func(rr[:, 1]))
        region_only = dict(
            region=r,
            events=int(rr[r, 0]),
            change=float(rr[r, 1]),
            omit=omit(g, n, rr[r, 1], rr[r, 0]),
        )
        result[key] = dict(
            cell=record, issue=issue, regionIssue=region_issue, region=region_only
        )
    return result


def subsets(start, t, labels, diff):
    out = {}
    yrs = np.array([int(day(v)[:4]) for v in t])
    for y in sorted(set(yrs)):
        part = yrs == y
        out[str(y)] = {"events": int(labels[part, 0].sum()), **summarize(diff[part])}
    windows = {}
    for y in start:
        part = (yrs == y) | (yrs == y + 1)
        windows[str(y)] = {
            "events": int(labels[part, 0].sum()),
            **summarize(diff[part]),
        }
    return out, windows


def report(phase, mode, s, data, draw, examples):
    t = data["t"]
    labels = data["labels"]
    raw = data["raw"][s]
    out = dict(
        start=day(t[0]),
        endExclusive=day(t[-1] + 30),
        issues=len(t),
        cellIssues=len(t) * a.N,
        events=int(labels[:, 0].sum()),
        occupied=int(labels[:, 1].sum()),
        maxLedgerError=data["maxLedgerError"],
    )
    out["models"] = {name: node(raw[:, i], labels) for i, name in enumerate(NODES)}
    original = c.read(c.OUT / f"{phase}.json")[mode]["30"]
    out["maxSummaryError"] = check(out, original)
    steps = {}
    for i in range(1, len(NODES)):
        change = differences(raw[:, i], raw[:, i - 1])
        stage = steps[NODES[i]] = summarize(change)
        if i >= 4:
            first, repeat = data["stages"][s, :, i - 4].sum(0)
            assert abs(first + repeat - stage["gain"]) < 1e-7
            stage.update(firstForecast=float(first), repeatForecast=float(repeat))
    out["steps"] = steps
    refs = out["comparisons"] = {}
    for q, r in enumerate(REFERENCES):
        diff = differences(raw[:, -1], raw[:, r])
        years, windows = subsets(PHASES[phase], t, labels, diff)
        total = summarize(diff)
        n = labels[:, 0].sum()
        a0 = data["high"][s, :, q].sum(0)
        aggregate = data["strata"][s, :, q].sum(0)
        sub = {
            name: dict(zip(COLUMNS, row.tolist(), strict=True))
            for name, row in zip(STRATA, aggregate, strict=True)
        }
        for key in (
            "gain",
            "firstLog",
            "repeatLog",
            "exposure",
            "binary",
            "conditional",
        ):
            for members in (STRATA[:2], STRATA[2:]):
                assert abs(sum(sub[k][key] for k in members) - total[key]) < 1e-7
        assert (
            abs(total["gain"] / n - original["methods"][ARCHIVE[r]]["choiceMinus"])
            < 1e-9
        )
        assert abs(sum(steps[k]["gain"] for k in NODES[r + 1 :]) - total["gain"]) < 1e-7
        v = refs[NODES[r]] = dict(
            total=total,
            gainPerEvent=float(total["gain"] / n),
            ranges=ranges(diff, labels, draw),
            positiveIssues=int(np.sum(diff[:, 0] > 0)),
            positiveOccupancyIssues=int(np.sum(diff[:, 6] > 0)),
            high=dict(
                size=int(a0[0]),
                refSum=float(a0[1]),
                makotoSum=float(a0[2]),
                observed=int(a0[3]),
            ),
            strata=sub,
            annual=years,
            windows=windows,
            issues=np.column_stack([t, labels[:, :2], diff]).tolist(),
        )
        if phase == "extension":
            rows = sorted(
                [row for row in examples if row["s"] == s and row["q"] == q],
                key=lambda x: x["j"],
            )
            v["influences"] = extreme(t, labels, diff, data["regions"][s, :, q], rows)
    return out


def run():
    verify()
    records = dict(
        issueColumns=["daySinceEpoch", "events", "occupied", *ISSUE_FIELDS],
        locationValues=["mean", "chance"],
        units="All additive scores are total nats except Brier reductions in total squared error. Ranges use count per event, binary and conditional per occupied and Brier per million cells. Model Brier losses are per million.",
        path=list(NODES),
    )
    examples = c.read(CACHE / "cases.json")
    for phase in PHASES:
        data = read_phase(phase)
        draw = weights(len(data["t"]))
        records[phase] = {
            mode: report(phase, mode, s, data, draw, examples)
            for s, mode in enumerate(c.MODES)
        }
        for mode, d in records[phase].items():
            print(
                phase,
                mode,
                d["events"],
                d["occupied"],
                d["maxLedgerError"],
                d["maxSummaryError"],
            )
    a.save(HERE / "results.json", records)


if __name__ == "__main__":
    run()
