"""Aggregate score tapes in chronological order. No model is estimated here."""

import sys
import numpy as np
from archive import OLD, OUT, N, SCENARIOS, PHASES, HORIZONS, TRIALS, save, read, daynum
from decision import paired, judge
from score import PROBS, METHODS, blockpath, NR
from study import check


def values(a):
    return {k: float(x / a[0]) for k, x in zip(METHODS, a[1:], strict=True)} | {
        "n": int(a[0])
    }


def rates(v):
    b = v[6:].reshape(10, 3)
    n = int(b[:, 0].sum())
    count = int(b[:, 2].sum())
    return dict(
        brier=float(1.0e6 * v[0] / n),
        log=float(v[1]),
        error=float(np.abs(b[:, 1] - b[:, 2]).sum() / count),
        bands=b.tolist(),
        originalHigh=v[2:6].tolist(),
        expectedOccupied=float(b[:, 1].sum()),
    )


def improve(a, b):
    count = b[:, 6::3].sum(1)
    n = b[:, 8::3].sum(1)

    def error(p):
        return abs(p[:, 7::3] - p[:, 8::3]).sum(1) / n

    return np.c_[
        1.0e6 * (b[:, 0] - a[:, 0]) / count,
        (a[:, 1] - b[:, 1]) / n,
        error(b) - error(a),
    ]


def compare(p, t):
    z = np.zeros((len(np.unique(t)), 5, 36))
    np.add.at(z, np.unique(t, return_inverse=True)[1], p)
    rng = np.random.default_rng(3)
    ix = rng.integers(len(z), size=(2000, len(z)))
    freq = np.bincount(
        (ix + len(z) * np.arange(len(ix))[:, None]).ravel(), minlength=len(z) * len(ix)
    ).reshape(len(ix), len(z))
    base = z.sum(0)
    sampled = (freq @ z.reshape(len(z), -1)).reshape(len(ix), 5, 36)
    ans = {}
    for i in (0, 1, 2, 4):
        gap = improve(base[None, 3], base[None, i])[0]
        lo, hi = np.quantile(
            improve(sampled[:, 3], sampled[:, i]), [0.025, 0.975], axis=0
        )
        ans[PROBS[i]] = {
            k: [float(v), float(low), float(high)]
            for k, v, low, high in zip(("brier", "log", "error"), gap, lo, hi, strict=True)
        }
    return ans


def omit(a):
    order = np.argsort(-a[:, 0], kind="stable")
    return [values(a[order[k:]].sum(0)) for k in (1, 10)]


def pack(phase, h, s, blocks, chosen):
    scenario = SCENARIOS[s]
    bands = np.unique(np.concatenate([b["quarters"] for b in blocks]))
    coarse = np.zeros((len(bands), NR, 7))
    windows, years, curves = {}, {}, {}
    for y, b in zip(PHASES[phase], blocks, strict=True):
        coarse[bands.searchsorted(b["quarters"])] += b["coarse"][s]
        totals = np.c_[b["raw"][s, :, 0], b["gains"][s]]
        windows[str(y)] = totals.sum(0)
        for yr in (y, y + 1):
            valid = (b["t"] >= daynum(yr)) & (b["t"] < daynum(yr + 1))
            if valid.any():
                years[str(yr)] = totals[valid].sum(0)
        curves[str(y)] = dict(q=float(b["q"]), parameters=b["curves"][s].tolist())
    a = coarse.reshape(-1, 7)
    region = paired(a)
    annual = paired(np.array(list(years.values())))
    whole = paired(np.array(list(windows.values())), "windows")
    large, ten = omit(a)
    sec = np.sum([b["sector"][s] for b in blocks], axis=0)
    total = a.sum(0)
    pooled = values(total)
    forecasts = np.concatenate([b["probs"][s] for b in blocks])
    t = np.concatenate([b["t"] for b in blocks])
    raw = np.concatenate([b["raw"][s] for b in blocks]).sum(0)
    assert np.allclose(total, np.sum(list(years.values()), axis=0), rtol=0, atol=1e-6)
    assert np.allclose(total, sec.sum(0), atol=1e-6, rtol=0)
    assert total[0] == raw[0]
    n = int(total[0])
    methods = {}
    for i, k in enumerate(METHODS):
        expected, first, repeat = raw[4 + i * 3 : 7 + i * 3]
        g = pooled[k]
        d = dict(
            gain=g,
            selectedMinus=pooled["selected"] - g,
            withoutLargest=large[k],
            withoutTen=ten[k],
            expected=float(expected),
            firstLog=float(first),
            repeatLog=float(repeat),
            score=float(raw[3] - raw[1] + n * g),
        )
        for key, op, draws in [
            ("regionRange", "pairedRange", region),
            ("yearRange", "pairedYear", annual),
            ("windowRange", "pairedWindow", whole),
        ]:
            d[key] = draws[0][i].tolist() if draws is not None else None
            d[op] = draws[1][i].tolist() if draws is not None else None
        methods[k] = d
    prob = {k: rates(v) for k, v in zip(PROBS, forecasts.sum(0), strict=True)}
    old = read(OLD / f"results/scores-{phase}-{h}.json")
    assert (
        n == old["Soon"]["counts"]["events"]
        and abs(raw[3] - raw[1] - old["Soon"]["score"]) < 1e-4
    )
    assert abs(prob["Soon"]["brier"] - 1.0e6 * old["Soon"]["brier"]) < 1e-6
    key = "deep-delayed" if s else "deep"
    assert abs(old["gains"][key]["gain"] - methods["oldDeep"]["gain"]) < 1e-9
    if not s:
        for i, k in enumerate(("ridge", "cart")):
            assert abs(old["gains"][k]["gain"] - pooled[METHODS[3 + i]]) < 1e-9
    elif h == 1 and phase != "dev":
        checked = read(OLD / "results/delays.json")[phase]["delayed"]["gainsVsSoon"]
        for i, k in enumerate(("ridge", "cart")):
            assert abs(checked[k] - pooled[METHODS[3 + i]]) < 1e-9
    variants = {}
    for k in TRIALS:
        parts = {
            p: sum(
                read(OUT / f"gains/{h}-{y}.json")[scenario][p][k] for y in PHASES[phase]
            )
            / n
            for p in ("fixed", "dynamic")
        }
        variants[k] = dict(**parts, gain=sum(parts.values()))
    assert abs(variants[chosen]["gain"] - pooled["selected"]) < 1e-9
    return dict(
        issues=len(t),
        cellIssues=len(t) * N,
        events=n,
        occupied=int(raw[2]),
        expectedSoon=float(raw[1]),
        scoreSoon=float(raw[3] - raw[1]),
        methods=methods,
        sectors=[values(k) for k in sec],
        years={y: values(v) for y, v in years.items()},
        windows={y: values(v) for y, v in windows.items()},
        variants=variants,
        probabilities=prob,
        changes=compare(forecasts, (t / 91.3125).astype(int)),
        curves=curves,
    )


def summarize(phase, chosen):
    out = {s: {} for s in SCENARIOS}
    for h in HORIZONS:
        data = []
        for y in PHASES[phase]:
            with np.load(blockpath(h, y), allow_pickle=False) as b:
                data.append(dict(b))
        for s, name in enumerate(SCENARIOS):
            row = pack(phase, h, s, data, chosen)
            out[name][str(h)] = row
            print(
                phase,
                name,
                h,
                {k: round(v["gain"], 6) for k, v in row["methods"].items()},
                flush=True,
            )
    save(OUT / f"{phase}.json", out)
    return out


if __name__ == "__main__":
    chosen = check()
    if sys.argv[1] == "verdict":
        data = {phase: read(OUT / f"{phase}.json") for phase in PHASES}
        ans = judge(data)
        print(ans)
        save(OUT / "verdict.json", ans)
    else:
        summarize(sys.argv[1], chosen)
