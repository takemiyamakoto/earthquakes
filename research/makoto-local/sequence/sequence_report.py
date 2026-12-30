"""Paired comparisons against earlier immutable censuses on the same issues."""

from pathlib import Path
import sys
import numpy as np
import trail as t
import learner as l
import score_path as s
import judge

if Path(judge.__file__).resolve() != t.o.OLD / "judge.py":
    raise ImportError("Wrong bootstrap")
ORIG = (
    "Soon",
    "priorRidge",
    "priorCart",
    "oldRidge",
    "oldCart",
    "oldMakoto",
    "halfRidge",
    "halfCart",
    "halfMakoto",
)
SOURCE = np.array([0, 1, 2, 5, 6, 7, 9, 10, 11])
ADAPT = ("adaptiveRegional", "adaptiveDirect")
ADJUST = np.array([6, 2])
NAMES = (*ORIG, *ADAPT, *l.NAMES)
assert len(NAMES) == len(set(NAMES))
OFFSET = "halfMakoto"
NEEDED = ("Soon", OFFSET, "oldMakoto", "adaptiveRegional")


def pick(values):
    return max(l.STRENGTHS, key=lambda k: min(values[k]))


def selection():
    gains = {m: [] for m in l.STRENGTHS}
    for h in t.DAYS:
        with np.load(s.path(h, 2012)) as d, np.load(s.prior(h, 2012)) as old:
            for m in gains:
                j = l.NAMES.index(f"sequence-{m}-makoto")
                gains[m].extend(
                    (d["daily"][:, :, j, 1].sum(1) / old["labels"][:, 0].sum()).tolist()
                )
    return dict(choice=pick(gains), relativeTo=OFFSET, gains=gains)


def adaptive(h, y):
    return t.r.CACHE / f"score-{h}-{y}.npz"


def load(h, y, i):
    with (
        np.load(s.path(h, y)) as new,
        np.load(s.prior(h, y)) as old,
        np.load(adaptive(h, y)) as prev,
    ):
        times = old["t"]
        quarters = old["quarters"]
        for data in (new, prev):
            np.testing.assert_array_equal(data["t"], times)
            np.testing.assert_array_equal(data["quarters"], quarters)
        prior = old["daily"][i]
        areas = old["areas"][i]
        raw = prev["raw"][i][:, ADJUST, :]
        extra = np.stack(
            [
                raw[:, :, 1],
                raw[:, :, 0],
                raw[:, :, 2],
                raw[:, :, 0] + raw[:, :, 1] - raw[:, :, 2],
            ],
            axis=2,
        )
        all_scores = np.concatenate(
            (
                prior[:, SOURCE, :4],
                prior[:, [7], :4] + extra,
                prior[:, [s.SOURCE], :4] + new["daily"][i],
            ),
            axis=1,
        )
        blocks = np.concatenate(
            (
                areas[:, :, :1],
                areas[:, :, SOURCE + 1],
                areas[:, :, [8]] + prev["areas"][i][:, :, ADJUST],
                areas[:, :, [s.SOURCE + 1]] + new["areas"][i],
            ),
            axis=-1,
        )
        labels = old["labels"]
        dynamic = new["dynamic"][i]
    assert all_scores.shape == (len(times), len(NAMES), 4)
    np.testing.assert_allclose(
        blocks.sum((0, 1)),
        np.r_[labels[:, 0].sum(), all_scores[:, :, 1].sum(0)],
        rtol=0,
        atol=1.0e-7,
    )
    np.testing.assert_allclose(
        all_scores[:, :, 1],
        all_scores[:, :, 2]
        + all_scores[:, :, 3]
        + labels[:, [2]]
        - all_scores[:, :, 0],
        rtol=0,
        atol=1.0e-7,
    )
    return times, quarters, labels, all_scores, blocks, dynamic


def reference(phase, h, i, result):
    if phase == "dev":
        return
    name = t.SCENARIOS[i]
    prior = t.c.read(t.o.OUT / f"{phase}.json")[str(h)][name]
    regional = t.c.read(t.r.OUT / "corrected" / f"{phase}.json")[name][str(h)]
    assert result["events"] == prior["events"] == regional["events"]
    for k in ORIG:
        v = prior["methods"][k]
        assert abs(result["methods"][k]["gain"] - v["gain"]) < 1.0e-10
        assert abs(result["methods"][k]["expected"] - v["expected"]) < 1.0e-7
    for k, key in zip(ADAPT, ("local-makoto", "direct-makoto"), strict=True):
        assert abs(result["methods"][k]["gain"] - regional["gains"][key]) < 1.0e-10
        assert (
            abs(result["methods"][k]["expected"] - regional["expected"][key]) < 1.0e-7
        )


def collect(phase, h, i, choice):
    prefix = f"sequence-{choice}-"
    target = NAMES.index(prefix + "makoto")
    areas = {}
    windows = []
    years = {}
    totals = np.zeros((len(NAMES), 4))
    observations = np.zeros(4)
    dynamic = np.zeros(3)
    issues = 0
    for y in t.PHASES[phase]:
        times, q, labels, daily, blocks, count = load(h, y, i)
        totals += daily.sum(0)
        observations += labels.sum(0)
        dynamic += count
        issues += len(times)
        for j, quarter in enumerate(q):
            areas[int(quarter)] = areas.get(int(quarter), 0) + blocks[j]
        windows.append(blocks.sum((0, 1)))
        for yr in (y, y + 1):
            ix = (times >= t.a.daynum(yr)) & (times < t.a.daynum(yr + 1))
            if ix.any():
                years[str(yr)] = np.r_[labels[ix, 0].sum(), daily[ix, :, 1].sum(0)]
    den = int(observations[0])
    windows = np.asarray(windows)
    regions = np.concatenate(list(areas.values()), axis=0)
    pooled = np.r_[den, totals[:, 1]]
    for rows in (regions, windows, np.array(list(years.values()))):
        np.testing.assert_allclose(rows.sum(0), pooled, rtol=0, atol=1.0e-7)
    regional = judge.bootstrap(regions, target)
    periods = judge.bootstrap(windows, target, True)

    def drop(rows, j):
        if len(rows) == 1:
            return None
        diff = pooled - rows
        return float(np.min((diff[:, target + 1] - diff[:, j + 1]) / diff[:, 0]))

    report = {}
    for j, k in enumerate(NAMES):
        d = totals[j]
        report[k] = dict(
            gain=float(d[1] / den),
            score=float(observations[3] + d[1]),
            expected=float(d[0]),
            first=float(d[2]),
            repeat=float(d[3]),
            difference=float((totals[target, 1] - d[1]) / den),
            regionQuarter=regional[1][j].tolist(),
            window=None if periods is None else periods[1][j].tolist(),
            yearsWon=sum(int(v[target + 1] > v[j + 1]) for v in years.values()),
            minimumWithoutRegionQuarter=drop(regions, j),
            minimumWithoutWindow=drop(windows, j),
        )

    def compact(row):
        return dict(
            events=int(row[0]),
            **dict(zip(NAMES, (row[1:] / row[0]).tolist(), strict=True)),
        )

    result = dict(
        target=NAMES[target],
        issues=issues,
        cells=t.N * issues,
        events=den,
        occupied=int(observations[1]),
        dynamicCells=int(dynamic[0]),
        dynamicEvents=int(dynamic[1]),
        dynamicMass=float(dynamic[2]),
        methods=report,
        years={k: compact(v) for k, v in years.items()},
        windows=[compact(v) for v in windows],
    )
    reference(phase, h, i, result)
    print(
        phase,
        t.SCENARIOS[i],
        h,
        *[
            round(report[k]["gain"], 6)
            for k in (
                OFFSET,
                prefix + "ridge",
                prefix + "cart",
                prefix + "makoto",
                prefix + "noHistory",
            )
        ],
        flush=True,
    )
    return result


def verdict(choice, main, ext):
    out = {}
    for h in map(str, t.DAYS):
        for name in t.SCENARIOS:
            a = main[name][h]["methods"]
            b = ext[name][h]["methods"]
            prefix = f"sequence-{choice}-"

            def passed(k):
                return (
                    a[k]["regionQuarter"][0] > 0
                    and a[k]["window"][0] > 0
                    and b[k]["difference"] > 0
                )

            failed = [
                k for k in (*NEEDED, prefix + "ridge", prefix + "cart") if not passed(k)
            ]
            out[f"{name}-{h}"] = dict(
                failed=failed, history=passed(prefix + "noHistory")
            )
    return dict(
        choice=choice,
        passed=all(not d["failed"] for d in out.values()),
        history=all(d["history"] for d in out.values()),
        checks=out,
    )


if __name__ == "__main__":
    phase = sys.argv[1]
    if phase != "dev":
        import seal_sequence

        seal_sequence.check()
    choice = selection()["choice"]
    data = {
        name: {str(h): collect(phase, h, i, choice) for h in t.DAYS}
        for i, name in enumerate(t.SCENARIOS)
    }
    t.c.save(t.OUT / f"{phase}.json", data)
    if phase == "extension":
        t.c.save(
            t.OUT / "verdict.json",
            verdict(choice, t.c.read(t.OUT / "replay.json"), data),
        )
