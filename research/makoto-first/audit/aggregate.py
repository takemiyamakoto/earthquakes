"""Check every issue's accounting, independent aggregates, choice and decision."""

from datetime import date
import sys
import numpy as np

from issues import HERE, PERIOD, DAYS, MODES, N, compare, o, verify

SEAL = "a809b93e337214debb233e9a5d971168d8bd35b4378173371bd0e9936e639ab4"
ORIGINAL = (
    "Soon",
    "priorRidge",
    "priorCart",
    "priorMix",
    "priorAnchor",
    "oldRidge",
    "oldCart",
    "oldMakoto",
)
NAMES = ORIGINAL + (
    "blend",
    "halfRidge",
    "halfCart",
    "halfMakoto",
    "fullRidge",
    "fullCart",
    "fullMakoto",
    "halfShared",
    "fullShared",
    "halfMarkRidge",
    "halfMarkCart",
    "halfOldP",
    "halfPoisson",
    "fullMarkRidge",
    "fullMarkCart",
    "fullOldP",
    "fullPoisson",
)
PARENTS = list(range(17)) + [11] * 4 + [14] * 4
MAPPING = {
    "priorAnchor": "anchor",
    "oldRidge": "separate-ridge",
    "oldCart": "separate-cart",
    "oldMakoto": "separate-makoto",
}
KEYS = {
    "rate": "globalRate",
    "placement": "spatial",
    "occupied": "expectedOccupied",
    "bandError": "error",
    "omit1": "withoutLargest",
    "omit10": "withoutTen",
    "regionsVsSoon": "rangeRegion",
    "blocksVsSoon": "rangeWindow",
}


def tape(h, y):
    with np.load(o.CACHE / f"scores-{h}-{y}.npz") as data:
        f = dict(data)
    with np.load(o.past.path(h, y)) as prev:
        for k in ("labels", "t", "quarters"):
            np.testing.assert_array_equal(f[k], prev[k])
        for k, n in (("daily", 8), ("areas", 9), ("sectors", 9)):
            np.testing.assert_array_equal(
                f[k][..., :n, :] if k == "daily" else f[k][..., :n],
                prev[k][..., :n, :] if k == "daily" else prev[k][..., :n],
            )
    start = (date(y, 1, 1) - date(1970, 1, 1)).days
    limit = o.a.daynum(y + 2) if y < 2026 else o.a.daynum(2026, 12, 22)
    np.testing.assert_array_equal(f["t"], np.arange(start, limit - h + 1, h))
    t, z = f["t"], f["labels"]
    d = f["daily"]
    assert d.shape == (2, len(t), len(NAMES), 38) and np.all(np.isfinite(d))
    assert np.all(d[:, :, :, 0] > 0) and np.min(d[:, :, :, 4]) >= 0
    assert np.all(d[:, :, :, 6:8] >= 0) and np.all(
        d[:, :, :, 6:8] <= z[None, :, None, :2]
    )
    assert np.all(d[:, :, :, 8::3].sum(-1) == N)
    assert np.all(d[:, :, :, 10::3].sum(-1) == z[None, :, None, 1])
    for j, k in enumerate(PARENTS[17:], 17):
        ix = [0, 1, 2, 3, 6, 7]
        np.testing.assert_array_equal(d[:, :, j, ix], d[:, :, k, ix])
    residual = compare(
        d[:, :, :, 1],
        d[:, :, :, 2] + d[:, :, :, 3] + z[None, :, None, 2] - d[:, :, :, 0],
    )
    qids = np.floor(t / 91.3125).astype(int)
    assert list(f["quarters"]) == sorted(set(qids))
    for i, q in enumerate(f["quarters"]):
        rows = qids == q
        sums = f["areas"][:, i].sum(1)
        assert np.all(sums[:, 0] == z[rows, 0].sum())
        residual = max(residual, compare(sums[:, 1:], d[:, :, :17, 1][:, rows].sum(1)))
    assert np.all(f["sectors"][:, :, 0].sum(1) == z[:, 0].sum())
    residual = max(
        residual, compare(f["sectors"][:, :, 1:].sum(1), d[:, :, :17, 1].sum(1))
    )
    return f, residual


def count_ranges(scores, choice, exhaust):
    n = len(scores)
    if n == 1:
        return None, None
    if exhaust:
        idx = (np.arange(n**n)[:, None] // n ** np.arange(n)) % n
        a = sum(scores[col] for col in idx.T)
    else:
        # Draw exactly the original stream, sum indexed rows independently.
        rng = np.random.default_rng(3)
        draws = []
        for _ in range(200):
            idx = rng.integers(n, size=(10, n), dtype=np.int32)
            draws.append(np.stack([scores[j].sum(0) for j in idx]))
        a = np.vstack(draws)
    assert np.all(a[:, 0] > 0)
    raw = a[:, 1:] / a[:, :1]

    def bounds(x):
        return np.percentile(x, [2.5, 97.5], axis=0).T

    return bounds(raw[:, [choice]] - raw), bounds(raw)


def probability_ranges(t, labels, d, choice):
    qid = np.floor(t / 91.3125)
    q = np.unique(qid)
    b = np.stack([d[qid == v, :, 4:6].sum(0) for v in q])
    den = np.array(
        [[N * np.count_nonzero(qid == v) / 1e6, labels[qid == v, 1].sum()] for v in q]
    )
    delta = (b - b[:, [choice]]) * [1, -1]
    ix = np.random.default_rng(3).integers(len(q), size=(2000, len(q)))
    draws = delta[ix].sum(1) / den[ix].sum(1)[:, None, :]
    return np.percentile(draws, [2.5, 97.5], axis=0).transpose(1, 2, 0)


def summary(s, choice, folds, reported, prior):
    d = np.concatenate([f["daily"][s] for f in folds])
    labels = np.concatenate([f["labels"] for f in folds])
    t = np.concatenate([f["t"] for f in folds])
    n, occ = labels[:, :2].sum(0)
    q = sorted(set(np.floor(t / 91.3125).astype(int)))
    assert reported["events"] == n and reported["occupied"] == occ
    assert reported["issues"] == len(t) and reported["cells"] == N * len(t)
    assert len(q) == reported["quarters"] and tuple(reported["methods"]) == NAMES
    if prior:
        assert (n, occ, len(t)) == (prior["events"], prior["occupied"], prior["issues"])
    windows = np.stack(
        [np.r_[f["labels"][:, 0].sum(), f["daily"][s, :, :17, 1].sum(0)] for f in folds]
    )
    sectors = np.stack([f["sectors"][s] for f in folds]).sum(0)
    areas = np.zeros((len(q), *folds[0]["areas"].shape[2:]))
    for f in folds:
        for j, value in enumerate(f["quarters"]):
            areas[q.index(value)] += f["areas"][s, j]
    areas = areas.reshape(-1, 18)
    largest = np.argsort(-areas[:, 0], kind="stable")

    def omit(k):
        left = np.delete(areas, largest[:k], axis=0).sum(0)
        return left[1:] / left[0]

    cut1, cut10 = omit(1), omit(10)
    exceed = max(
        compare(windows, reported["windows"]), compare(sectors, reported["sectors"])
    )
    past = 0.0
    intervals = {
        "regions": count_ranges(areas, choice, False),
        "blocks": count_ranges(windows, choice, True),
    }
    calibration = probability_ranges(t, labels, d, choice)
    years = np.asarray(
        [date.fromordinal(int(v) + date(1970, 1, 1).toordinal()).year for v in t]
    )
    wins = np.zeros(17, int)
    assert set(reported["years"]) == {str(k) for k in years}
    for y in sorted(set(years)):
        part = years == y
        rec = reported["years"][str(y)]
        count, active = labels[part, :2].sum(0)
        assert count == rec["events"] and active == rec["occupied"]
        score = d[part].sum(0)
        gains = score[:17, 1] / count
        wins += gains[choice] > gains
        brier = 1e6 * (score[:, 4] - score[choice, 4]) / (N * part.sum())
        binary = (score[choice, 5] - score[:, 5]) / active
        exceed = max(
            exceed,
            compare(rec["gains"], gains),
            compare(rec["brier"], brier),
            compare(rec["binary"], binary),
        )
    totals = d.sum(0)
    for j, name in enumerate(NAMES):
        target = reported["methods"][name]
        k = PARENTS[j]
        r = totals[j]
        mean, loggain, first, repeat, loss, binary, hits, any_hits = r[:8]
        gain = loggain / n
        groups = r[8:].reshape(-1, 3)
        rate = (
            labels[:, 0] @ np.log(d[:, j, 0] / labels[:, 2]) + labels[:, 2].sum() - mean
        ) / n
        vals = dict(
            gain=gain,
            score=labels[:, 3].sum() + loggain,
            expected=mean,
            change=totals[choice, 1] / n - gain,
            rate=rate,
            placement=gain - rate,
            first=first,
            repeat=repeat,
            brier=loss * 1e6 / (N * len(t)),
            log=binary,
            brierSaved=(loss - totals[choice, 4]) * 1e6 / (N * len(t)),
            logGain=(totals[choice, 5] - binary) / occ,
            bands=groups,
            occupied=groups[:, 1].sum(),
            bandError=abs(groups[:, 1] - groups[:, 2]).sum() / occ,
            omit1=cut1[k],
            omit10=cut10[k],
            qBrier=calibration[j, 0],
            qLog=calibration[j, 1],
        )
        for key, (pair, raw) in intervals.items():
            vals[key] = None if pair is None else pair[k]
            vals[key + "VsSoon"] = None if raw is None else raw[k]
        exact = dict(
            misses=n - hits,
            occupiedMisses=occ - any_hits,
            betterYears=wins[k],
            betterSectors=(sectors[:, choice + 1] > sectors[:, k + 1]).sum(),
        )
        assert all(target[key] == value for key, value in exact.items())
        assert set(vals) | set(exact) == set(target)
        for key, value in vals.items():
            if value is None:
                assert target[key] is None
            else:
                tol = (
                    1e-7
                    if key
                    in (
                        "score",
                        "expected",
                        "bands",
                        "log",
                        "first",
                        "repeat",
                        "occupied",
                    )
                    else 1e-9
                )
                exceed = max(exceed, compare(target[key], value, tol))
        if j < 8 and prior:
            old = prior["methods"][MAPPING.get(name, name)]
            for key in (
                "gain",
                "score",
                "expected",
                "rate",
                "placement",
                "first",
                "repeat",
                "brier",
                "log",
                "bands",
                "occupied",
                "bandError",
                "misses",
                "occupiedMisses",
                "omit1",
                "omit10",
                "blocksVsSoon",
                "regionsVsSoon",
            ):
                oldval = old[KEYS.get(key, key)]
                if oldval is None:
                    assert target[key] is None
                else:
                    past = max(past, compare(oldval, target[key]))
    return dict(
        events=int(n),
        occupied=int(occ),
        issues=len(t),
        maxRebuildError=exceed,
        maxPriorError=past,
    )


def check_seal():
    assert o.a.digest(o.LOCK) == SEAL
    lock = o.READ(o.LOCK)
    scores = {"half": [], "full": []}
    for h in DAYS:
        folds = [tape(h, b)[0] for b in PERIOD["dev"]]
        den = sum(x["labels"][:, 0].sum() for x in folds)
        for opt in scores:
            j = NAMES.index(opt + "Makoto")
            scores[opt].extend(
                [
                    sum(x["daily"][s, :, j, 1].sum() for x in folds) / den
                    for s in range(2)
                ]
            )
    for opt in scores:
        compare(scores[opt], lock["gains"][opt], 1e-12)
    selected = "full" if min(scores["full"]) > min(scores["half"]) else "half"
    assert selected == lock["choice"]
    return selected


def verdict(opt):
    r = o.READ(o.OUT / "replay.json")
    ext = o.READ(o.OUT / "extension.json")
    actual = o.READ(o.OUT / "verdict.json")
    refs = [
        "Soon",
        "priorRidge",
        "priorCart",
        "oldRidge",
        "oldCart",
        "oldMakoto",
        opt + "Ridge",
        opt + "Cart",
    ]
    assert (
        tuple(actual["order"]) == NAMES
        and actual["choice"] == opt
        and actual["controls"] == refs
    )
    for h in r:
        by_mode = []
        for mode in MODES:
            main = r[h][mode]
            d = main["methods"]
            a = d[opt + "Makoto"]
            later = ext[h][mode]["methods"]
            decisions = dict(
                worthwhile=a["gain"] >= 0.001,
                years=d["Soon"]["betterYears"] >= 8,
                sectors=d["Soon"]["betterSectors"] >= 3,
                omit=a["omit1"] > 0,
                total=0.95 <= a["expected"] / main["events"] <= 1.05,
            )
            for ref in refs:
                decisions[ref + "Regions"] = d[ref]["regions"][0] > 0
                decisions[ref + "Blocks"] = d[ref]["blocks"][0] > 0
                decisions[ref + "Extension"] = (
                    later[opt + "Makoto"]["gain"] > later[ref]["gain"]
                )
            p = d["oldMakoto"]
            improved = all(
                x[opt + "Makoto"]["brier"] < x["oldMakoto"]["brier"]
                and x[opt + "Makoto"]["log"] > x["oldMakoto"]["log"]
                for x in (d, later)
            )
            robust = improved and min(p["qBrier"][0], p["qLog"][0]) > 0
            result = dict(
                tests=decisions,
                count=all(decisions.values()),
                calibration=improved,
                robust=robust,
            )
            assert actual["details"][h][mode] == result
            by_mode.append(result)
        for k in ("count", "calibration", "robust"):
            assert actual["passed"][k][h] == all(v[k] for v in by_mode)
    return actual["passed"]


def run(phase):
    verify(phase)
    opt = check_seal()
    main = o.READ(o.OUT / f"{phase}.json")
    prior = o.READ(o.c.OUT / f"{phase}.json") if phase != "dev" else None
    result = dict(choice=opt, seal=SEAL, days={})
    for h in DAYS:
        rows = [tape(h, y) for y in PERIOD[phase]]
        out = result["days"][str(h)] = dict(maxAccountingError=max(x[1] for x in rows))
        for s, mode in enumerate(MODES):
            ref = prior[mode][str(h)] if prior else None
            rec = summary(
                s,
                NAMES.index(opt + "Makoto"),
                [x[0] for x in rows],
                main[str(h)][mode],
                ref,
            )
            out[mode] = rec
            print(phase, h, mode, rec, flush=True)
    if phase == "extension":
        result["passed"] = verdict(opt)
    o.SAVE(HERE / f"{phase}-aggregate.json", result)


if __name__ == "__main__":
    run(sys.argv[1])
