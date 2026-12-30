"""Paired inference and one development-only choice for the M3 correction."""

import sys
from datetime import datetime, timezone
import numpy as np
from localdata import (
    a,
    DAYS,
    MODES,
    N,
    CHOICE as LOCK,
    OUT,
    PHASES as PERIOD,
    READ,
    SAVE,
    TMP,
    ROOT,
    HERE,
    bootstrap,
    o,
)
from compare import NAMES, K, path, BASE, OPTIONS

COUNTS = K
PARENTS = list(range(K))
assert len(set(NAMES)) == K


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
                (
                    sum(
                        (z["daily"][:, :, j, 1] - z["daily"][:, :, BASE, 1]).sum(axis=1)
                        for z in rows
                    )
                    / n
                ).tolist()
            )
    return dict(choice=max(OPTIONS, key=lambda opt: sum(scores[opt])), gains=scores)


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
        support=sum(f["support"][s].sum(0) for f in folds).tolist(),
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


FILES = (
    "PLAN.md",
    "PLAN.sha256",
    "settings.md",
    "micro.py",
    "sources.json",
    "localdata.py",
    "kernel.py",
    "compare.py",
    "drive.py",
    "decide.py",
    "search/Cargo.toml",
    "search/Cargo.lock",
    "search/src/main.rs",
    "test_local.py",
    "results/coverage.json",
    "results/dev.json",
)


def state():
    assert a.digest(HERE / "PLAN.md") == (HERE / "PLAN.sha256").read_text().split()[0]
    files = [HERE / f for f in FILES]
    files.extend(
        [
            o.HERE / "SHA256SUMS",
            o.LOCK,
            o.c.LOCK,
            a.DECISION,
            *o.spatial.CATALOGS,
            TMP / "catalog.npz",
        ]
    )
    for y in (2008, 2010, 2012):
        files.append(TMP / f"near-{y}.npz")
        files.extend(TMP / f"fit-{h}-{y}.npz" for h in DAYS)
        if y >= 2010:
            files.extend(path(h, y) for h in DAYS)
            files.append(OUT / f"fits/{y}.json")
    return dict(
        **select(), digests={str(f.relative_to(ROOT)): a.digest(f) for f in files}
    )


def check():
    old = READ(LOCK)
    old.pop("utc")
    if state() != old:
        raise ValueError("development record has changed")
    print("Verified", old["choice"], a.digest(LOCK), flush=True)
    return old["choice"]


def references(opt):
    return (
        "Soon",
        "priorRidge",
        "priorCart",
        "oldRidge",
        "oldCart",
        "oldMakoto",
        "stateMakoto",
        opt + "Ridge",
        opt + "Cart",
    )


def verdict(d, e, opt):
    m = d["methods"]
    base = m["oldMakoto"]
    chosen = m[opt + "Makoto"]
    extra = e["methods"]
    test = dict(
        material=base["change"] >= 0.005,
        years=base["betterYears"] >= 8,
        sectors=base["betterSectors"] >= 3,
        omit=chosen["omit1"] > base["omit1"],
        total=abs(chosen["expected"] / d["events"] - 1) <= 0.05,
        misses=chosen["misses"] <= base["misses"],
    )
    for key in references(opt):
        test[key + "Regions"] = m[key]["regions"][0] > 0
        test[key + "Blocks"] = m[key]["blocks"][0] > 0
        test[key + "Extension"] = extra[key]["change"] > 0
    good = all(
        t["oldMakoto"][k] > 0 for t in (m, extra) for k in ("brierSaved", "logGain")
    )
    return dict(
        count=all(test.values()),
        tests=test,
        calibration=good and min(base["qLog"][0], base["qBrier"][0]) > 0,
    )


def main(phase):
    if phase == "seal":
        if LOCK.exists():
            raise ValueError("already locked")
        SAVE(LOCK, dict(utc=datetime.now(timezone.utc).isoformat(), **state()))
        print(READ(LOCK)["gains"])
        check()
        return
    opt = select()["choice"] if phase == "dev" else check()
    if phase == "check":
        return
    if phase == "verdict":
        r, e = [READ(OUT / (p + ".json")) for p in ("replay", "extension")]
        rows = {h: {s: verdict(r[h][s], e[h][s], opt) for s in MODES} for h in r}
        passed = {
            k: {h: all(row[s][k] for s in MODES) for h, row in rows.items()}
            for k in ("count", "calibration")
        }
        SAVE(
            OUT / "verdict.json",
            dict(
                choice=opt,
                details=rows,
                passed=passed,
                order=NAMES,
                controls=references(opt),
            ),
        )
        print(passed)
        return
    result = {}
    for h in DAYS:
        result[str(h)] = {}
        folds = [load(h, y) for y in PERIOD[phase]]
        for s, name in enumerate(MODES):
            item = summary(folds, s, opt)
            result[str(h)][name] = item
            m = item["methods"]
            print(
                phase,
                h,
                name,
                item["events"],
                opt,
                " ".join(
                    f"{k} {m[k]['gain']:+.6f}"
                    for k in [
                        "oldMakoto",
                        "stateMakoto",
                        opt + "Ridge",
                        opt + "Cart",
                        opt + "Makoto",
                        opt + "Shift",
                        opt + "Transfer",
                    ]
                ),
                flush=True,
            )
    SAVE(OUT / (phase + ".json"), result)


if __name__ == "__main__":
    main(sys.argv[1])
