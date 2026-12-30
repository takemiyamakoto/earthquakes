"""Earlier historical controls, ranked probability capture and paired ranges."""

from itertools import product
import sys

import numpy as np

from layers import OLD, HERE, HORIZONS, obs, digest, SAVE, READ
from occupy import MODELS, PERIODS, N
import evaluate as archive

CONTROLS = ("Soon", "oldMakoto", "halfMakoto", "anchor", "binaryRidge", "binaryCart")
ALL = tuple(archive.NAMES) + MODELS[3:]


def draws():
    y = np.random.default_rng(3401).integers(12, size=(20000, 12))
    b = np.array(list(product(range(6), repeat=6)))

    def weights(a):
        return np.column_stack([(a == j).sum(1) for j in range(a.shape[1])]).astype(
            float
        )

    return dict(year=weights(y), block=np.repeat(weights(b), 2, axis=1))


def gained(n, z, score):
    d = (score - score[..., -1:, :]) * np.array([1e6, -1])
    return d / np.stack([n, z], axis=-1)[..., None, :]


def compare(scores, den, weights):
    total = gained(*den.sum(0), scores.sum(0))
    annual = gained(*den.T, scores)
    wins = (annual > 0).sum(0)
    result = {
        k: dict(gain=total[i].tolist(), wins=wins[i].tolist())
        for i, k in enumerate(ALL[:-1])
    }
    for scheme, mix in weights.items():
        totals = (mix @ scores.reshape(len(scores), -1)).reshape(len(mix), -1, 2)
        changes = gained(*(mix @ den).T, totals)
        bounds = np.quantile(changes, [0.025, 0.975], axis=0).transpose(1, 2, 0)
        for j, k in enumerate(result):
            result[k][scheme] = bounds[j].tolist()
    return result


def metrics(x, n, z):
    bands = x[5:35].reshape(10, 3)
    assert bands[:, 0].sum() == n and bands[:, 2].sum() == z
    return dict(
        brier=float(1e6 * x[0] / n),
        log=float(x[1] / z),
        logTotal=x[1],
        expected=bands[:, 1].sum(),
        bandError=np.abs(bands[:, 1] - bands[:, 2]).sum() / z,
        aboveMean=int(x[2]),
        occupiedHits=int(x[3]),
        eventHits=int(x[4]),
        bands=bands.tolist(),
        high=x[35:44].reshape(3, 3).tolist(),
        fixedHigh=x[44],
    )


def align(h, phase, raw):
    years = []
    original = []
    for y in PERIODS[phase]:
        record = raw["windows"][str(y)][str(h)]
        file = archive.path(h, y)
        assert digest(file) == record["prior"]
        with np.load(file, allow_pickle=False) as prev:
            p = prev["daily"][..., 4:6]
            dates = prev["t"]
        for year, detail in record["annual"].items():
            yr = int(year)
            selected = (dates >= obs.a.daynum(yr)) & (dates < obs.a.daynum(yr + 1))
            assert int(selected.sum()) == detail["issues"]
            older = p[:, selected].sum(1)
            np.testing.assert_allclose(
                older[:, [0, 7, 11]],
                np.array(detail["totals"])[:, :3, :2],
                atol=1e-7,
                rtol=0,
            )
            if yr >= 2012:
                original.append(older)
                years.append(detail)
    return years, np.array(original)


def decision(replay, extension):
    return {
        h: all(
            replay[h][s]["paired"][k]["wins"][0] >= 8
            and min(extension[h][s]["paired"][k]["gain"]) > 0
            and all(
                min(pair) > 0
                for name in ("year", "block")
                for pair in replay[h][s]["paired"][k][name]
            )
            for s in obs.MODES
            for k in CONTROLS
        )
        for h in replay
    }


def assess(phase):
    raw = READ(HERE / f"{phase}.json")
    archive_scores = READ(OLD / f"results/{phase}.json")
    weights = draws() if phase == "replay" else {}
    results = {}
    for h in HORIZONS:
        annual, old = align(h, phase, raw)
        n = N * sum(k["issues"] for k in annual)
        z = sum(k["occupied"] for k in annual)
        events = sum(k["events"] for k in annual)
        den = np.array([[k["issues"] * N, k["occupied"]] for k in annual])
        values = np.array([k["totals"] for k in annual])
        working = dict(
            cells=n, issues=n // N, occupied=z, events=events, annual=den.tolist()
        )
        for s, mode in enumerate(obs.MODES):
            total = values[:, s].sum(0)
            models = {k: metrics(total[j], n, z) for j, k in enumerate(MODELS)}
            scores = np.concatenate([old[:, s], values[:, s, 3:, :2]], axis=1)
            assert scores.shape == (len(annual), len(ALL), 2)
            if phase != "dev":
                previous = archive_scores[str(h)][mode]
                assert (
                    previous["occupied"] == z
                    and previous["events"] == events
                    and previous["cells"] == n
                )
                expected = [
                    [previous["methods"][key][field] for field in ("brier", "log")]
                    for key in archive.NAMES
                ]
                np.testing.assert_allclose(
                    old[:, s].sum(0) * [1e6 / n, 1], expected, rtol=0, atol=1e-7
                )
            paired = compare(scores, den, weights)
            working[mode] = dict(
                models=models, paired=paired, annualScores=scores.tolist()
            )
            print(
                h,
                mode,
                "new over older",
                [(k, paired[k]["gain"]) for k in CONTROLS],
                flush=True,
            )
        results[str(h)] = working
    out = dict(
        phase=phase,
        controls=CONTROLS,
        orderedModels=ALL,
        metrics=["brierPerMillion", "logPerOccupied"],
        results=results,
    )
    if phase == "extension":
        out["pass"] = decision(READ(HERE / "replay-scores.json")["results"], results)
    SAVE(HERE / f"{phase}-scores.json", out)


if __name__ == "__main__":
    assess(sys.argv[1])
