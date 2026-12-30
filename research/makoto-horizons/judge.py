"""Paired comparisons with predeclared gates. Every difference uses the same rows."""

from itertools import product
import sys
import numpy as np

from common import OUT, PERIOD, DAYS, MODES, LOCK, a, read, save, years
from replay import NAMES, K, path
from learn import MODES as TYPES


def total(h, y):
    with np.load(path(h, y)) as f:
        return dict(f)


def select():
    dev = {}
    for h in (7, 30):
        rows = [total(h, y) for y in PERIOD["dev"]]
        n = sum(r["labels"][:, 0].sum() for r in rows)
        gain = sum(r["daily"][:, :, :, 1].sum(1) for r in rows) / n
        dev[h] = {k: gain[:, j].tolist() for j, k in enumerate(NAMES)}
    worst = {
        mode: min(v for h in (7, 30) for v in dev[h][mode + "-makoto"])
        for mode in TYPES
    }
    return dict(
        winner=max(TYPES, key=worst.get),
        worst=worst,
        scores={str(h): v for h, v in dev.items()},
    )


def bootstrap(rows, idx, exact=False):
    n = len(rows)
    if n < 2:
        return None
    if exact:
        if n > 6:
            raise ValueError("too many windows")
        totals = rows[np.asarray(list(product(range(n), repeat=n)))].sum(1)
    else:
        rng = np.random.default_rng(3)
        samples = []
        for _ in range(100):
            ix = rng.integers(0, n, (20, n), dtype=np.int32)
            weights = np.bincount(
                (ix + n * np.arange(20)[:, None]).ravel(), minlength=n * 20
            ).reshape(20, n)
            samples.append(weights @ rows)
        totals = np.vstack(samples)
    if totals[:, 0].min() <= 0:
        raise ValueError("No events in draw")
    gains = totals[:, 1:] / totals[:, [0]]
    return np.quantile(gains, [0.025, 0.975], axis=0).T, np.quantile(
        gains[:, [idx]] - gains, [0.025, 0.975], axis=0
    ).T


def aggregate(x):
    return dict(
        events=int(x[0]),
        **{k: float(v / x[0]) for k, v in zip(NAMES, x[1:], strict=True)},
    )


def summarize(folds, report, chosen):
    s = MODES.index(report)
    idx = NAMES.index(chosen + "-makoto")
    dt = np.concatenate([v["t"] for v in folds])
    y = np.concatenate([v["labels"] for v in folds])
    obs = y.sum(0)
    d = np.concatenate([v["daily"][s] for v in folds])
    n = int(obs[0])
    occ = int(obs[1])
    rows = np.column_stack([y[:, 0], d[:, :, 1]])
    yrs = {
        year: rows[(dt >= a.daynum(year)) & (dt < a.daynum(year + 1))].sum(0)
        for year in range(2008, 2027)
        if dt.min() < a.daynum(year + 1) and a.daynum(year) <= dt.max()
    }
    windows = np.array(
        [np.r_[v["labels"][:, 0].sum(), v["daily"][s, :, :, 1].sum(0)] for v in folds]
    )
    sectors = sum(v["sectors"][s] for v in folds)
    quarters = np.unique(np.concatenate([v["quarters"] for v in folds]))
    coarse = np.zeros((len(quarters), *folds[0]["areas"].shape[-2:]))
    for v in folds:
        coarse[quarters.searchsorted(v["quarters"])] += v["areas"][s]
    coarse = coarse.reshape(-1, K + 1)
    order = np.argsort(-coarse[:, 0], kind="stable")
    totals = rows.sum(0)
    np.testing.assert_allclose(totals, coarse.sum(0), atol=1e-7, rtol=0)
    np.testing.assert_allclose(totals, sectors.sum(0), atol=1e-7, rtol=0)
    regional = bootstrap(coarse, idx)
    blocked = bootstrap(windows, idx, True)
    annual = bootstrap(np.array(list(yrs.values())), idx)
    methods = {}
    for j, (name, r) in enumerate(zip(NAMES, d.sum(0), strict=True)):
        due = d[:, j, 0]
        world = float(np.sum(y[:, 0] * np.log(due / y[:, 2]) + y[:, 2] - due))
        bins = r[8:].reshape(-1, 3)
        data = dict(
            gain=float(r[1] / n),
            totalGain=float(r[1]),
            score=float(obs[3] + r[1]),
            expected=float(r[0]),
            spatial=float((r[1] - world) / n),
            globalRate=world / n,
            first=float(r[2]),
            repeat=float(r[3]),
            brier=float(1e6 * r[4] / bins[:, 0].sum()),
            log=float(r[5]),
            misses=n - int(r[6]),
            occupiedMisses=occ - int(r[7]),
            bands=bins.tolist(),
            error=float(abs(bins[:, 1] - bins[:, 2]).sum() / occ),
            expectedOccupied=float(bins[:, 1].sum()),
            choiceMinus=float((totals[idx + 1] - totals[j + 1]) / n),
            withoutLargest=aggregate(coarse[order[1:]].sum(0))[name],
            withoutTen=aggregate(coarse[order[10:]].sum(0))[name],
        )
        for label, pair in (
            ("Region", regional),
            ("Window", blocked),
            ("Year", annual),
        ):
            for prefix, i in (("range", 0), ("paired", 1)):
                data[prefix + label] = pair[i][j].tolist() if pair is not None else None
        methods[name] = data
    return dict(
        events=n,
        occupied=occ,
        issues=len(rows),
        cellIssues=a.N * len(rows),
        methods=methods,
        sectors=[aggregate(v) for v in sectors],
        years={str(y): aggregate(v) for y, v in yrs.items()},
        windows=[aggregate(v) for v in windows],
    )


def compare(phase):
    blocks = years(phase)
    winner = select()["winner"] if phase == "dev" else read(LOCK)["winner"]
    results = {s: {} for s in MODES}
    for h in DAYS:
        folds = [total(h, b) for b in blocks]
        for s in MODES:
            data = summarize(folds, s, winner)
            results[s][str(h)] = data
            print(
                phase,
                h,
                s,
                data["events"],
                " ".join(f"{k} {v['gain']:+.6f}" for k, v in data["methods"].items()),
                flush=True,
            )
    save(OUT / (phase + ".json"), results)


def evaluate(result, extension, choice):
    target = choice + "-makoto"
    m = result["methods"]
    c = m[target]
    tests = dict(
        threshold=c["gain"] >= 0.001,
        years=sum(v[target] > 0 for v in result["years"].values()) >= 8,
        sectors=sum(v[target] > 0 for v in result["sectors"]) >= 3,
        omit=c["withoutLargest"] > 0,
        totals=abs(c["expected"] / result["events"] - 1) <= 0.05,
    )
    for ref in ("Soon", "priorRidge", "priorCart", choice + "-ridge", choice + "-cart"):
        tests[ref + "Region"] = m[ref]["pairedRegion"][0] > 0
        tests[ref + "Window"] = m[ref]["pairedWindow"][0] > 0
        tests[ref + "Extension"] = extension["methods"][ref]["choiceMinus"] > 0
    return dict(passed=all(tests.values()), tests=tests)


def verdict():
    from freeze import check

    choice = check()
    main = read(OUT / "replay.json")
    extra = read(OUT / "extension.json")
    gates = {
        h: {s: evaluate(main[s][h], extra[s][h], choice) for s in MODES}
        for h in ("1", "7", "30")
    }
    passed = {h: all(v["passed"] for v in row.values()) for h, row in gates.items()}
    save(
        OUT / "verdict.json",
        dict(
            choice=choice,
            gates=gates,
            passed=passed,
            longer=passed["7"] and passed["30"],
            general=all(passed.values()),
        ),
    )
    print(choice, passed)


if __name__ == "__main__":
    if sys.argv[1] == "verdict":
        verdict()
    else:
        compare(sys.argv[1])
