"""Paired, whole-grid summary and the predeclared promotion decision."""

import sys
import seal
import numpy as np
import origins as o
from origins import sr, a, t, OUT, MODES, DAYS, PHASES, read, save
import score_place as score
from score_place import NEW, LIMITS
from judge import bootstrap
# Loaded the placement seal before upstream modules modify sys.path.

CONTROLS = (
    "Soon",
    "priorRidge",
    "priorCart",
    "oldRidge",
    "oldCart",
    "oldMakoto",
    "halfMakoto",
    "adaptiveRegional",
    "adaptiveDirect",
    "sequence-half-ridge",
    "sequence-half-cart",
)
BASE = "sequence-half-makoto"
LABELS = (*CONTROLS, *NEW)
REFS = ("sequence", "ridge", "cart", "Soon", "halfMakoto", "adaptiveRegional")
TARGET = LABELS.index("makoto")
PRE = [sr.NAMES.index(z) for z in CONTROLS]
SOURCE = sr.NAMES.index(BASE)


def block(h, y, s):
    days, q, labels, z, areas, _ = sr.load(h, y, s)
    with np.load(score.path(h, y)) as tape:
        np.testing.assert_array_equal(days, tape["days"])
        np.testing.assert_array_equal(q, tape["quarters"])
        f = tape["daily"][s]
        daily = np.concatenate((z[:, PRE], z[:, [SOURCE]] + f[:, :, :4]), axis=1)
        r = np.concatenate(
            (
                areas[:, :, [0] + [j + 1 for j in PRE]],
                areas[:, :, [SOURCE + 1]] + tape["areas"][s],
            ),
            axis=2,
        )
        support = tape["support"][s]
    assert np.isfinite(daily).all() and np.isfinite(f).all()
    np.testing.assert_allclose(
        r.sum((0, 1)),
        np.r_[labels[:, 0].sum(), daily[:, :, 1].sum(0)],
        rtol=0,
        atol=1e-7,
    )
    return days, q, labels, daily, r, f, support


def quarter_test(days, p, labels):
    _, ids = np.unique((days / 91.3125).astype(int), return_inverse=True)
    groups = np.zeros((ids.max() + 1, len(NEW), 4))
    np.add.at(groups[:, :, 0], ids, p[:, :, 4] - p[:, [score.K], 4])
    np.add.at(groups[:, :, 1], ids, p[:, [score.K], 5] - p[:, :, 5])
    np.add.at(groups[:, :, 2], ids, np.full((len(days), len(NEW)), o.N))
    np.add.at(
        groups[:, :, 3], ids, np.broadcast_to(labels[:, [1]], (len(days), len(NEW)))
    )
    idx = np.random.default_rng(3).integers(0, len(groups), (2000, len(groups)))
    d = groups[idx].sum(1)
    return np.quantile(
        d[:, :, :2] / d[:, :, 2:] * [1e6, 1], [0.025, 0.975], axis=0
    ).transpose(1, 2, 0)


def inspect(phase, h, s):
    years = PHASES[phase]
    chunks = [block(h, y, s) for y in years]
    day, labels, daily, p, supp = [
        np.concatenate([z[i] for z in chunks]) for i in (0, 2, 3, 5, 6)
    ]
    regions = {}
    windows = []
    for _, quarters, _, _, geo, _, _ in chunks:
        for idx, q in enumerate(quarters):
            regions[int(q)] = regions.get(int(q), 0) + geo[idx]
        windows.append(geo.sum((0, 1)))
    areas = np.concatenate(list(regions.values()))
    windows = np.array(windows)
    events, occupied = map(int, labels[:, :2].sum(0))
    cells = int(len(day) * o.N)
    sums = daily.sum(0)
    previous = read(o.SIX / f"sequence/results/{phase}.json")[MODES[s]][str(h)]
    if events != previous["events"] or len(day) != previous["issues"]:
        raise ValueError("Prior mismatch")
    baseline = previous["methods"]["Soon"]["score"]
    for k, name in enumerate((*CONTROLS, BASE)):
        parent = previous["methods"][name]
        np.testing.assert_allclose(
            sums[k, :2],
            [parent["expected"], parent["gain"] * events],
            rtol=0,
            atol=1e-7,
        )
    for rows in (areas, windows):
        np.testing.assert_allclose(
            rows.sum(0), np.r_[events, sums[:, 1]], atol=1e-7, rtol=0
        )
    regional = bootstrap(areas, TARGET)
    temporal = bootstrap(windows, TARGET, True)
    opposite = quarter_test(day, p, labels)
    yearscores = {}
    for year in range(years[0], years[-1] + 2):
        mask = (day >= a.daynum(year)) & (day < a.daynum(year + 1))
        if mask.any():
            n = int(labels[mask, 0].sum())
            yearscores[str(year)] = dict(
                events=n,
                issues=int(mask.sum()),
                gains=dict(
                    zip(LABELS, (daily[mask, :, 1].sum(0) / n).tolist(), strict=True)
                ),
            )
    busy = areas[:, 0].argmax()

    def dropped(rows, k):
        if len(rows) == 1:
            return None
        return (
            (sums[TARGET, 1] - sums[k, 1]) - (rows[:, TARGET + 1] - rows[:, k + 1])
        ) / (events - rows[:, 0])

    totals = p.sum(0)
    methods = {}
    for i, name in enumerate(LABELS):
        item = dict(
            expected=float(sums[i, 0]),
            score=float(baseline + sums[i, 1]),
            gain=float(sums[i, 1] / events),
            first=float(sums[i, 2]),
            repeat=float(sums[i, 3]),
            change=float((sums[TARGET, 1] - sums[i, 1]) / events),
            region=regional[1][i].tolist(),
            window=None if temporal is None else temporal[1][i].tolist(),
            yearsWon=sum(
                int(row["gains"]["makoto"] > row["gains"][name])
                for row in yearscores.values()
            ),
            omitBusiest=float(dropped(areas, i)[busy]),
            minimumWithoutRegionQuarter=float(dropped(areas, i).min()),
            minimumWithoutBlock=None
            if len(windows) == 1
            else float(dropped(windows, i).min()),
        )
        if name in NEW:
            j = NEW.index(name)
            r = totals[j]
            bands = r[12:].reshape(10, 3)
            assert (
                int(bands[:, 0].sum()) == cells and int(bands[:, 2].sum()) == occupied
            )
            item.update(
                expectedOccupied=float(bands[:, 1].sum()),
                brier=float(r[4] / cells * 1e6),
                binary=float(r[5] / occupied),
                binaryTotal=float(r[5]),
                brierSaved=float((r[4] - totals[score.K, 4]) / cells * 1e6),
                logGain=float((totals[score.K, 5] - r[5]) / occupied),
                qBrier=opposite[j, 0].tolist(),
                qLog=opposite[j, 1].tolist(),
                bands=bands.tolist(),
                misses={
                    str(k): events - int(r[6 + 2 * b]) for b, k in enumerate(LIMITS)
                },
                occupiedMisses={
                    str(k): occupied - int(r[7 + 2 * b]) for b, k in enumerate(LIMITS)
                },
            )
        methods[name] = item
    return dict(
        issues=len(day),
        events=events,
        occupied=occupied,
        cells=cells,
        quarters=len(regions),
        support=supp.sum(0).tolist(),
        busiest=dict(
            quarter=list(regions)[busy // t.r.NR],
            region=int(busy % t.r.NR),
            events=int(areas[busy, 0]),
        ),
        methods=methods,
        years=yearscores,
        windows=windows.tolist(),
    )


def decision(row, later):
    m = row["methods"]
    ref = m["sequence"]
    chosen = m["makoto"]
    tests = dict(
        material=ref["change"] >= 0.002,
        annual=ref["yearsWon"] >= 8,
        omission=ref["omitBusiest"] > 0,
        expected=abs(chosen["expected"] / row["events"] - 1) <= 0.05,
        captureOne=chosen["misses"]["1304"] < ref["misses"]["1304"],
        captureFive=chosen["misses"]["6520"] <= ref["misses"]["6520"],
        brier=ref["brierSaved"] >= 0,
        binary=ref["logGain"] >= 0,
    )
    for k in REFS:
        tests[k + "Region"] = m[k]["region"][0] > 0
        tests[k + "Time"] = m[k]["window"][0] > 0
        tests[k + "Extension"] = later["methods"][k]["change"] > 0
    return dict(passed=all(tests.values()), tests=tests)


def main(phase):
    seal.verify()
    if phase == "verdict":
        d, e = [read(OUT / f"{p}.json") for p in ("replay", "extension")]
        details = {h: {s: decision(d[h][s], e[h][s]) for s in MODES} for h in d}
        ok = {h: all(r["passed"] for r in details[h].values()) for h in d}
        save(
            OUT / "verdict.json",
            dict(
                selected="makoto",
                order=LABELS,
                passed=ok,
                promote=all(ok.values()),
                details=details,
            ),
        )
        print(ok)
        return
    assert phase in ("replay", "extension")
    tables = {}
    for h in DAYS:
        tables[str(h)] = {}
        for i, name in enumerate(MODES):
            row = inspect(phase, h, i)
            methods = row["methods"]
            print(
                phase,
                h,
                name,
                row["events"],
                " ".join(
                    f"{k} {v['gain']:+.6f}" for k, v in methods.items() if k in NEW
                ),
                flush=True,
            )
            tables[str(h)][name] = row
    save(OUT / f"{phase}.json", tables)


if __name__ == "__main__":
    main(sys.argv[1])
