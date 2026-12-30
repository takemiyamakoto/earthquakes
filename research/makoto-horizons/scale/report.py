"""Pair every comparison on identical cell windows and resampling indices."""

from itertools import product
import numpy as np

import fields as f
import learn as l
from run import path

MODELS = tuple(u + "_" + v for u in l.MODES for v in l.METHODS)
OLD = ("earlierRidge", "earlierCART", "earlierMix")
ALL = MODELS + OLD + ("Soon",)
SCENARIOS = f.data.SCENARIOS
REFERENCES = ("Soon", "ridge", "cart", *OLD)


def collect(phase, h, s):
    regions = {}
    rows = {}
    maxerr = 0.0
    years = {}
    expected = 0.0
    score = 0.0
    for y in f.data.PHASES[phase]:
        with (
            np.load(path(h, y)) as new,
            np.load(f.data.C / f"scores-{h}-{y}.npz") as old,
        ):
            np.testing.assert_array_equal(new["t"], old["t"])
            np.testing.assert_array_equal(new["n"], old["raw"][s, :, 0])
            np.testing.assert_array_equal(new["quarters"], old["quarters"])
            maxerr = max(maxerr, float(new["maxErr"].max()))
            orig = old["coarse"][s]
            arr = np.concatenate(
                (
                    orig[:, :, :1],
                    new["coarse"][s],
                    orig[:, :, 1:4],
                    np.zeros_like(orig[:, :, :1]),
                ),
                axis=2,
            )
            for i, q in enumerate(new["quarters"]):
                regions[int(q)] = regions.get(int(q), 0) + arr[i]
            rows[y] = arr.sum((0, 1))
            daily = np.column_stack(
                (
                    new["n"],
                    new["gains"][s],
                    old["gains"][s, :, :3],
                    np.zeros(len(new["n"])),
                )
            )
            np.testing.assert_allclose(rows[y], daily.sum(0), rtol=0, atol=1e-7)
            for year in (y, y + 1):
                pick = (new["t"] >= f.data.daynum(year)) & (
                    new["t"] < f.data.daynum(year + 1)
                )
                if pick.any():
                    years[year] = daily[pick].sum(0)
            expected += float(old["raw"][s, :, 1].sum())
            score += float((old["raw"][s, :, 3] - old["raw"][s, :, 1]).sum())
    totals = np.stack(list(rows.values())).sum(0)
    blocks = np.concatenate(list(regions.values()), axis=0)
    np.testing.assert_allclose(blocks.sum(0), totals, rtol=0, atol=1e-7)
    np.testing.assert_allclose(
        np.stack(list(years.values())).sum(0), totals, rtol=0, atol=1e-7
    )
    prev = f.data.read(f.data.OUT / f"{phase}.json")[SCENARIOS[s]][str(h)]
    assert totals[0] == prev["events"]
    np.testing.assert_allclose(
        [expected, score], [prev["expectedSoon"], prev["scoreSoon"]], rtol=0, atol=1e-6
    )
    for i, name in enumerate(("ridge", "cart", "selected")):
        assert abs(totals[9 + i] / totals[0] - prev["methods"][name]["gain"]) < 1e-9
    return totals, rows, years, blocks, maxerr, expected, score


def draws(blocks, whole=False):
    n = len(blocks)
    if n == 1:
        return None
    if whole:
        assert n <= 6
        sample = blocks[np.asarray(list(product(range(n), repeat=n)))].sum(1)
    else:
        rng = np.random.default_rng(3)
        batches = []
        for _ in range(100):
            pick = rng.integers(n, size=(20, n), dtype=np.int32)
            counts = np.bincount(
                (pick + np.arange(20)[:, None] * n).ravel(), minlength=n * 20
            ).reshape(20, n)
            batches.append(counts @ blocks)
        sample = np.vstack(batches)
    assert sample[:, 0].min() > 0
    return sample[:, 1:] / sample[:, [0]]


def band(a):
    return None if a is None else np.quantile(a, [0.025, 0.975], axis=0).tolist()


def relative(a):
    return {key: float(v / a[0]) for key, v in zip(ALL, a[1:], strict=True)}


def by_year(rows):
    return {
        str(year): dict(events=int(row[0]), gains=relative(row))
        for year, row in rows.items()
    }


def summarize(phase, h, s):
    total, rows, years, idx, maxerr, expected, score = collect(phase, h, s)
    geo = draws(idx)
    temporal = draws(np.stack(list(rows.values())), True)
    gains = relative(total)
    compare = {}
    for mode in l.MODES:
        key = mode + "_mix"
        selected = ALL.index(key)
        table = {}
        for i, k in enumerate(ALL):
            diff = gains[key] - gains[k]
            table[k] = dict(
                gain=diff,
                region=band(geo[:, selected] - geo[:, i]),
                windows=None
                if temporal is None
                else band(temporal[:, selected] - temporal[:, i]),
                windowsWon=int(
                    sum(row[selected + 1] > row[i + 1] for row in rows.values())
                ),
                yearsWon=int(
                    sum(row[selected + 1] > row[i + 1] for row in years.values())
                ),
            )
        comparison = {
            k: table[mode + "_" + k] if k in l.METHODS else table[k]
            for k in (*REFERENCES, "noDaily")
        }
        rolling = (
            all(
                v["region"][0] > 0 and v["windows"][0] > 0
                for k, v in comparison.items()
                if k != "noDaily"
            )
            if temporal is not None
            else None
        )
        extra = all(v["gain"] > 0 for k, v in comparison.items() if k != "noDaily")
        attribution = (
            (
                comparison["noDaily"]["region"][0] > 0
                and comparison["noDaily"]["windows"][0] > 0
            )
            if temporal is not None
            else None
        )
        compare[mode] = dict(
            contrasts=comparison,
            rolling=rolling,
            positive=extra,
            attribution=attribution,
        )
    if h == 30 and s == 0:
        old = f.data.read(f.data.OLD / f"results/scores-{phase}-30.json")["gains"][
            "geometry-b-local"
        ]["gain"]
    else:
        old = None
    return dict(
        events=int(total[0]),
        expected=expected,
        scoreSoon=score,
        gains=gains,
        byWindow=by_year(rows),
        byYear=by_year(years),
        normalizations=compare,
        geometryBLocal=old,
        maxTotalError=maxerr,
    )


def report(phase):
    result = {
        str(h): {s: summarize(phase, h, i) for i, s in enumerate(SCENARIOS)}
        for h in f.H
    }
    f.data.save(f.OUT / f"{phase}.json", result)
    return result


def winner(dev):
    minima = {
        m: min(row[s]["gains"][m + "_mix"] for row in dev.values() for s in SCENARIOS)
        for m in l.MODES
    }
    return dict(choice=max(l.MODES, key=minima.get), minimum=minima)


def decision():
    mode = f.data.read(f.LOCK)["choice"]
    main = f.data.read(f.OUT / "replay.json")
    last = f.data.read(f.OUT / "extension.json")
    test = {}
    for h in ("7", "30"):
        for s in SCENARIOS:
            ref = main[h][s]
            check = ref["normalizations"][mode]
            compatible = ref["geometryBLocal"]
            test[f"{h}-{s}"] = dict(
                rolling=check["rolling"],
                attribution=check["attribution"],
                extension=last[h][s]["normalizations"][mode]["positive"],
                earlierGeometry=None
                if compatible is None
                else ref["gains"][mode + "_mix"] > compatible,
            )
    reliable = all(
        v["rolling"] and v["extension"] and v["earlierGeometry"] is not False
        for v in test.values()
    )
    return dict(
        choice=mode,
        cases=test,
        reliable=reliable,
        attribution=all(v["attribution"] for v in test.values()),
    )
