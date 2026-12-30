"""Paired rolling score differences. Keep both predeclared policies visible."""

from itertools import product
import sys
import numpy as np
import records as r
import run

ORIG = ("Soon", "priorRidge", "priorCart", "priorMix", "anchor", *r.earlier.APPROACHES)
PRIOR = ORIG[run.SOURCE]
NAMES = (*ORIG, *run.ALL)
assert PRIOR == "separate-makoto"


def draws(rows, whole=False):
    n = len(rows)
    if n == 1:
        return None
    if whole:
        assert n <= 6
        sample = rows[np.asarray(list(product(range(n), repeat=n)))].sum(1)
    else:
        rng = np.random.default_rng(3)
        samples = []
        for _ in range(100):
            ix = rng.integers(0, n, size=(20, n), dtype=np.int32)
            counts = np.bincount(
                (ix + np.arange(20)[:, None] * n).ravel(), minlength=20 * n
            ).reshape(20, n)
            samples.append(counts @ rows)
        sample = np.vstack(samples)
    assert (sample[:, 0] > 0).all()
    return sample[:, 1:] / sample[:, [0]]


def aggregate(row):
    return dict(zip(NAMES, (row[1:] / row[0]).tolist(), strict=True))


def collect(phase, h, s):
    prev = r.c.read(r.c.OUT / f"{phase}.json")[r.SCENARIOS[s]][str(h)]
    quarters = {}
    windows = []
    years = {}
    errors = []
    count = []
    issues = 0
    expected = np.zeros(len(NAMES))
    extra = np.zeros((len(run.ALL), 3))
    for y in r.PHASES[phase]:
        with np.load(run.path(h, y)) as new, np.load(r.previous(h, y)) as old:
            t = old["t"]
            np.testing.assert_array_equal(t, new["t"])
            np.testing.assert_array_equal(new["quarters"], old["quarters"])
            base = old["daily"][s]
            orig = old["areas"][s]
            raw = new["raw"][s]
            oldm = base[:, :, 0].sum(0)
            expected += np.r_[oldm, oldm[run.SOURCE] + raw[:, :, 1].sum(0)]
            extra += raw.sum(0)
            issues += len(t)
            errors.append(new["errors"][s])
            count.append(new["count"][s])
            arr = np.concatenate(
                (orig, new["areas"][s] + orig[:, :, [run.SOURCE + 1]]), axis=-1
            )
            day = np.column_stack(
                (
                    old["labels"][:, 0],
                    base[:, :, 1],
                    base[:, [run.SOURCE], 1] + raw[:, :, 0],
                )
            )
            for j, q in enumerate(old["quarters"]):
                quarters[int(q)] = quarters.get(int(q), 0) + arr[j]
            for yr in (y, y + 1):
                ix = (t >= r.c.a.daynum(yr)) & (t < r.c.a.daynum(yr + 1))
                if ix.any():
                    years[str(yr)] = day[ix].sum(0)
            one = day.sum(0)
            np.testing.assert_allclose(one, arr.sum((0, 1)), atol=1.0e-7, rtol=0)
            j = r.c.PERIOD[phase].index(y)
            ref = prev["windows"][j]
            assert ref["events"] == one[0]
            np.testing.assert_allclose(
                one[1 : len(ORIG) + 1] / one[0],
                [ref[k] for k in ORIG],
                atol=1.0e-10,
                rtol=0,
            )
            windows.append(one)
    windows = np.array(windows)
    totals = windows.sum(0)
    blocks = np.concatenate(list(quarters.values()), axis=0)
    np.testing.assert_allclose(blocks.sum(0), totals, atol=1.0e-7, rtol=0)
    np.testing.assert_allclose(
        np.stack(list(years.values())).sum(0), totals, atol=1.0e-7, rtol=0
    )
    dynamic = np.sum(count, 0)
    result = dict(
        issues=issues,
        cells=issues * r.c.N,
        events=int(totals[0]),
        dynamicCells=int(dynamic[0]),
        dynamicEvents=int(dynamic[1]),
        baselineDynamicMass=float(dynamic[2]),
        errors=np.max(errors, 0).tolist(),
        gains=aggregate(totals),
        expected=dict(zip(NAMES, expected.tolist(), strict=True)),
        years={
            k: dict(events=int(row[0]), **aggregate(row)) for k, row in years.items()
        },
        blocks=len(blocks),
    )
    drawsQ = draws(blocks)
    drawsW = draws(windows, True)
    for mode in run.MODES:
        key = mode + "-makoto"
        i = NAMES.index(key)
        gain, exposure, first = extra[run.ALL.index(key)]
        changes = dict(
            first=float(first),
            repeat=float(gain + exposure - first),
            exposure=float(-exposure),
        )
        refs = (
            "Soon",
            "priorRidge",
            "priorCart",
            "separate-ridge",
            "separate-cart",
            PRIOR,
            mode + "-ridge",
            mode + "-cart",
            mode + "-withoutTime",
        )
        comparisons = {}
        for ref in refs:
            j = NAMES.index(ref)

            def ci(draw):
                return (
                    None
                    if draw is None
                    else np.quantile(draw[:, i] - draw[:, j], [0.025, 0.975]).tolist()
                )

            def leave(rows):
                if len(rows) == 1:
                    return None
                reduced = totals - rows
                return float(
                    np.min((reduced[:, i + 1] - reduced[:, j + 1]) / reduced[:, 0])
                )

            comparisons[ref] = dict(
                delta=float((totals[i + 1] - totals[j + 1]) / totals[0]),
                yearsWon=sum(int(row[i + 1] > row[j + 1]) for row in years.values()),
                regionQuarter=ci(drawsQ),
                period=ci(drawsW),
                minimumWithoutQuarterRegion=leave(blocks),
                minimumWithoutPeriod=leave(windows),
            )
        result[mode] = dict(changes=changes, comparisons=comparisons)
    return result


def select(dev):
    worst = {
        m: min(
            dev[s][str(h)][m]["comparisons"][PRIOR]["delta"]
            for h in r.H
            for s in r.SCENARIOS
        )
        for m in run.MODES
    }
    return dict(
        worst=worst, choice="local" if worst["local"] >= worst["direct"] else "direct"
    )


def decision(mode, main, ext):
    checks = {}
    for s in r.SCENARIOS:
        for h in map(str, r.H):
            a = main[s][h][mode]["comparisons"]
            b = ext[s][h][mode]["comparisons"]

            def passed(k):
                return (
                    a[k]["regionQuarter"][0] > 0
                    and a[k]["period"][0] > 0
                    and b[k]["delta"] > 0
                )

            failures = [
                k
                for k in (
                    "Soon",
                    "separate-ridge",
                    "separate-cart",
                    PRIOR,
                    mode + "-ridge",
                    mode + "-cart",
                )
                if not passed(k)
            ]
            checks[f"{s}-{h}"] = dict(
                failures=failures, temporal=passed(mode + "-withoutTime")
            )
    return dict(
        choice=mode,
        passed=all(not d["failures"] for d in checks.values()),
        temporal=all(d["temporal"] for d in checks.values()),
        checks=checks,
    )


if __name__ == "__main__":
    phase = sys.argv[1]
    if phase != "dev":
        import lock

        lock.check()
    data = {
        mode: {str(h): collect(phase, h, s) for h in r.H}
        for s, mode in enumerate(r.SCENARIOS)
    }
    r.c.save(r.OUT / f"{phase}.json", data)
    if phase == "dev":
        print(select(data))
    elif phase == "extension":
        mode = r.c.read(r.LOCK)["state"]["selection"]["choice"]
        verdict = decision(mode, r.c.read(r.OUT / "replay.json"), data)
        r.c.save(r.OUT / "decision.json", verdict)
        print(verdict)
