"""Paired scores, decision and all development alternatives."""

import sys
import numpy as np
from observations import a, DAYS, MODES, N, LOCK, OUT, PERIOD, READ, SAVE, years
from evaluate import NAMES, K, path
from judge import bootstrap

OPTIONS = ("half", "full")
COUNTS = 17
PARENTS = [*range(COUNTS), 11, 11, 11, 11, 14, 14, 14, 14]


def load(h, b):
    with np.load(path(h, b)) as f:
        return dict(f)


def select():
    scores = {opt: [] for opt in OPTIONS}
    for h in DAYS:
        rows = [load(h, b) for b in PERIOD["dev"]]
        n = sum(z["labels"][:, 0].sum() for z in rows)
        for opt in OPTIONS:
            j = NAMES.index(opt + "Makoto")
            scores[opt].extend(
                (sum(z["daily"][:, :, j, 1].sum(axis=1) for z in rows) / n).tolist()
            )
    return dict(choice=max(OPTIONS, key=lambda opt: min(scores[opt])), gains=scores)


def quarter_ranges(d, y, t, index):
    # Difference on complete worldwide quarters, never resample individual cells.
    q, group = np.unique((t / 91.3125).astype(int), return_inverse=True)
    if len(q) < 2:
        return None
    block = np.zeros((len(q), K, 4))
    np.add.at(block[:, :, 0], group, d[:, :, 4] - d[:, [index], 4])
    np.add.at(block[:, :, 1], group, d[:, [index], 5] - d[:, :, 5])
    np.add.at(block[:, :, 2], group, np.broadcast_to(y[:, 1, None], (len(y), K)))
    np.add.at(block[:, :, 3], group, N)
    idx = np.random.default_rng(3).integers(0, len(q), size=(2000, len(q)))
    mass = np.bincount(
        (idx + np.arange(2000)[:, None] * len(q)).ravel(), minlength=2000 * len(q)
    ).reshape(2000, -1)
    total = (mass @ block.reshape(len(q), -1)).reshape(-1, K, 4)
    values = total[:, :, :2] / total[:, :, [3, 2]] * np.array([1e6, 1])
    return np.quantile(values, [0.025, 0.975], axis=0).transpose(1, 2, 0)


def group_stats(y, d, idx, rows):
    tape = d[rows].sum(0)
    total = y[rows].sum(0)
    return dict(
        events=int(total[0]),
        occupied=int(total[1]),
        gains=(tape[:COUNTS, 1] / total[0]).tolist(),
        brier=((tape[:, 4] - tape[idx, 4]) * 1e6 / (N * np.sum(rows))).tolist(),
        binary=((tape[idx, 5] - tape[:, 5]) / total[1]).tolist(),
    )


def summary(folds, s, choice):
    idx = NAMES.index(choice + "Makoto")
    t, y, d = (
        np.concatenate(v)
        for v in (
            [f["t"] for f in folds],
            [f["labels"] for f in folds],
            [f["daily"][s] for f in folds],
        )
    )
    obs = y.sum(0)
    n, occ = map(int, obs[:2])
    windows = np.vstack(
        [
            np.r_[f["labels"][:, 0].sum(), f["daily"][s, :, :COUNTS, 1].sum(0)]
            for f in folds
        ]
    )
    q = np.unique(np.concatenate([f["quarters"] for f in folds]))
    areas = np.zeros((len(q), *folds[0]["areas"].shape[-2:]))
    for f in folds:
        areas[q.searchsorted(f["quarters"])] += f["areas"][s]
    flat = areas.reshape(-1, COUNTS + 1)
    sector = sum(f["sectors"][s] for f in folds)
    order = np.argsort(-flat[:, 0], kind="stable")
    drop1 = flat[order[1:]].sum(0)
    drop10 = flat[order[10:]].sum(0)
    np.testing.assert_allclose(flat.sum(0), windows.sum(0), rtol=0, atol=1.0e-7)
    np.testing.assert_allclose(sector.sum(0), windows.sum(0), rtol=0, atol=1.0e-7)
    regions = bootstrap(flat, idx)
    blocks = bootstrap(windows, idx, True)
    binary = quarter_ranges(d, y, t, idx)
    by_year = {}
    for year in range(2010, 2027):
        take = (t >= a.daynum(year)) & (t < a.daynum(year + 1))
        if take.any():
            by_year[str(year)] = group_stats(y, d, idx, take)
    results = {}
    totals = d.sum(0)
    for j, name in enumerate(NAMES):
        row = totals[j]
        k = PARENTS[j]
        level = d[:, j, 0]
        rate = float(np.sum(y[:, 0] * np.log(level / y[:, 2]) + y[:, 2] - level) / n)
        bands = row[8:].reshape(-1, 3)
        record = dict(
            gain=float(row[1] / n),
            score=float(obs[3] + row[1]),
            expected=float(row[0]),
            change=float((totals[idx, 1] - row[1]) / n),
            rate=rate,
            placement=float(row[1] / n - rate),
            first=float(row[2]),
            repeat=float(row[3]),
            brier=float(row[4] * 1e6 / (N * len(d))),
            log=float(row[5]),
            brierSaved=float((row[4] - totals[idx, 4]) * 1e6 / (N * len(d))),
            logGain=float((totals[idx, 5] - row[5]) / occ),
            bands=bands.tolist(),
            occupied=float(bands[:, 1].sum()),
            bandError=float(abs(bands[:, 1] - bands[:, 2]).sum() / occ),
            misses=n - int(row[6]),
            occupiedMisses=occ - int(row[7]),
            omit1=float(drop1[k + 1] / drop1[0]),
            omit10=float(drop10[k + 1] / drop10[0]),
            qBrier=binary[j, 0].tolist(),
            qLog=binary[j, 1].tolist(),
            betterYears=sum(r["gains"][idx] > r["gains"][k] for r in by_year.values()),
            betterSectors=int((sector[:, idx + 1] > sector[:, k + 1]).sum()),
        )
        for title, pair in [("regions", regions), ("blocks", blocks)]:
            record[title] = None if pair is None else pair[1][k].tolist()
            record[title + "VsSoon"] = None if pair is None else pair[0][k].tolist()
        results[name] = record
    return dict(
        events=n,
        occupied=occ,
        issues=len(d),
        quarters=len(q),
        cells=N * len(d),
        methods=results,
        years=by_year,
        windows=windows.tolist(),
        sectors=sector.tolist(),
    )


def references(choice):
    return (
        "Soon",
        "priorRidge",
        "priorCart",
        "oldRidge",
        "oldCart",
        "oldMakoto",
        choice + "Ridge",
        choice + "Cart",
    )


def verdict(replay, ext, opt):
    r = replay["methods"]
    selected = r[opt + "Makoto"]
    gates = dict(
        worthwhile=selected["gain"] >= 0.001,
        years=r["Soon"]["betterYears"] >= 8,
        sectors=r["Soon"]["betterSectors"] >= 3,
        omit=selected["omit1"] > 0,
        total=abs(selected["expected"] / replay["events"] - 1) <= 0.05,
    )
    for ref in references(opt):
        gates[ref + "Regions"] = r[ref]["regions"][0] > 0
        gates[ref + "Blocks"] = r[ref]["blocks"][0] > 0
        gates[ref + "Extension"] = ext["methods"][ref]["change"] > 0
    old = r["oldMakoto"]
    improved = all(
        row["methods"]["oldMakoto"][k] > 0
        for row in (replay, ext)
        for k in ("logGain", "brierSaved")
    )
    return dict(
        count=all(gates.values()),
        tests=gates,
        calibration=improved,
        robust=improved and old["qBrier"][0] > 0 and old["qLog"][0] > 0,
    )


def main(phase):
    if phase == "verdict":
        from seal import check

        opt = check()
        r, ex = [READ(OUT / f"{p}.json") for p in ("replay", "extension")]
        results = {h: {s: verdict(r[h][s], ex[h][s], opt) for s in MODES} for h in r}
        passed = {
            key: {h: all(row[s][key] for s in MODES) for h, row in results.items()}
            for key in ("count", "calibration", "robust")
        }
        SAVE(
            OUT / "verdict.json",
            dict(
                choice=opt,
                details=results,
                passed=passed,
                order=NAMES,
                controls=references(opt),
            ),
        )
        print(passed)
        return
    blocks = years(phase)
    opt = select()["choice"] if phase == "dev" else READ(LOCK)["choice"]
    result = {}
    for h in DAYS:
        folds = [load(h, b) for b in blocks]
        result[str(h)] = {}
        for s, mode in enumerate(MODES):
            rec = summary(folds, s, opt)
            result[str(h)][mode] = rec
            print(
                phase,
                h,
                mode,
                opt,
                rec["events"],
                " ".join(
                    f"{name} {rec['methods'][name]['gain']:+.6f}"
                    for name in (*references(opt), opt + "Makoto")
                ),
                flush=True,
            )
    SAVE(OUT / f"{phase}.json", result)


if __name__ == "__main__":
    main(sys.argv[1])
