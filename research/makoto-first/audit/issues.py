"""Independent first-issue rebuild from the archived input grid and exported terms."""

from concurrent.futures import ProcessPoolExecutor
from pathlib import Path
import sys

import numpy as np

HERE = Path(__file__).resolve().parent
MAIN = HERE.parent
sys.path.insert(0, str(MAIN))
import observations as o  # noqa: E402
import fit  # noqa: E402

PLAN = "de7e24d70dae244c2d77ae4f07d1136f7df12f18ee99b6059b0ab04172f2711b"
CACHE = o.CACHE / "audit"
N = 130392
EDGES = (1e-6, 1e-5, 1e-4, 1e-3, 1e-2, 0.05, 0.1, 0.25, 0.5)
PERIOD = {
    "dev": (2010, 2012),
    "replay": (2014, 2016, 2018, 2020, 2022, 2024),
    "extension": (2026,),
}
DAYS = (1, 7, 30)
MODES = ("revised", "delayed")


def verify(phase):
    assert __debug__ and o.a.digest(HERE / "PLAN.md") == PLAN
    assert PERIOD == o.PERIOD and o.DAYS == DAYS and MODES == o.MODES
    assert phase in PERIOD
    if phase != "dev":
        from seal import check

        check()
    if phase == "extension":
        assert (o.OUT / "replay.json").exists()


def compare(a, b, tol=1e-7):
    x, y = np.asarray(a), np.asarray(b)
    assert x.shape == y.shape
    err = float(np.max(np.abs(x - y)))
    if not err < tol:
        raise ArithmeticError(
            (err, tol, np.unravel_index(np.argmax(abs(x - y)), x.shape))
        )
    return err


def affine(f, columns):
    assert len(f["w"]) == len(columns)
    return np.dot(np.array(f["w"], dtype=float), np.asarray(columns)) + f["b"]


def leaves(tree, columns, active):
    if isinstance(tree, int):
        yield tree, active
        return
    left = affine(tree["a"], columns) <= tree["cut"]
    if tree["b"] is not None:
        left &= affine(tree["b"], columns) <= tree["cut"]
    yield from leaves(tree["left"], columns, left & active)
    yield from leaves(tree["right"], columns, ~left & active)


def terms(record, columns, family):
    for axes, source in zip(record["groups"], record["rules"], strict=True):
        v = [columns[k] for k in axes]
        if family == "makoto":
            for tag in ("relu", "deep"):
                prev = v.copy()
                for rule in source[tag]["units"]:
                    current = np.clip(affine(rule, prev), 0, None)
                    prev.append(current)
                    yield current
        t = source["geometry" if family == "makoto" else "cart"]["tree"]
        if t is not None:
            for j, (k, mask) in enumerate(leaves(t, v, np.ones(len(v[0]), bool))):
                assert j == k
                yield mask


def predict(record, raw):
    mark = record["task"] == "mark"
    x = np.clip(np.round(32 * (raw - record["center"]) / record["sd"]), -128, 128) / 32
    design = np.column_stack((np.ones(len(raw)), x))
    linear = design @ record["beta"]
    if not mark:
        linear = np.clip(linear, -0.6, 0.6)
    scores = [linear]
    for kind in ("cart", "makoto"):
        r = record[kind]
        delta = -design @ r["remove"]
        for value, weight in zip(terms(record, x.T, kind), r["alpha"], strict=True):
            delta += weight * value
        lim = 0.8 if mark else 0.32
        scores.append(linear + np.clip(delta, -lim, lim))
    result = np.column_stack(scores)
    if mark:
        return 1 / (1 + (0.08 / 0.92) * np.exp(-np.clip(result, -4, 4)))
    return np.maximum(-0.47, np.minimum(0.47, 0.65 * result))


def feature_grid(h):
    level, rel, flags, profile = np.indices((49, 12, 5, 9)).reshape(4, -1)
    return np.column_stack(
        (
            level / 2 - 18,
            np.ones(len(rel)) * np.log2(h),
            rel - 3,
            profile // 3,
            flags >= 1,
            flags >= 2,
            flags >= 3,
            flags >= 4,
            profile % 3,
        )
    )


def coefficients(y):
    with np.load(o.CACHE / f"history-{y}.npz") as f:
        assert f["last"] < o.a.daynum(y) - 2
        x = f["x"].astype(float)

    def saved(k):
        r = o.READ(o.OUT / f"fits/{y}-{k}.json")
        assert r["task"] == k and r["through"] == y - 1 and r["year"] == y
        return r

    state = saved("state")
    shared = saved("shared")
    mark = saved("mark")
    cold = np.column_stack((x, np.zeros(len(x))))
    elevated = np.column_stack((x, np.ones(len(x))))
    rates = np.column_stack(
        (predict(state, cold), predict(state, elevated), predict(shared, cold)[:, 2])
    )
    return rates, mark


def probability(m, q):
    log0 = -q * m
    return -np.expm1(log0), log0


def previous_models(h, y, s, mu, factors, coef):
    q, *params = o.past.params(h, y)[s]
    params = np.reshape(params, (3, 2))

    def earlier(m, k):
        if k == 3 and h == 30:
            return probability(m, q)
        alpha, b = params[k % 3]
        lv = -np.log1p(b * alpha * m) / b
        return -np.expm1(lv), lv

    out = [(mu, *probability(mu, q))]
    for j, r in enumerate(factors.T):
        m = mu * r
        out.append((m, *earlier(m, j)))
    base, p, lv = out[-1]
    for j in range(3):
        adjusted = p * (1 + (1 - p) * (coef[:, j] - 1))
        log0 = lv + np.log1p((1 - coef[:, j]) * p)
        out.append((adjusted + (base - p) * coef[:, j + 3], adjusted, log0))
    return out, q


def flags_from_archive(rows, t):
    raw = rows[rows["day"] == t]
    x = raw["z"]
    active = x[:, 24] > 0
    assert np.isin(x[:, 24], [0, 32]).all()
    # Exact cut points on the recorded 1/32-spaced standardized lattice.
    bins = np.select([x[:, 3] >= 22, x[:, 3] >= 0, x[:, 4] >= -9], [4, 3, 2], default=1)
    out = np.zeros(N, int)
    out[raw["cell"]] = bins * active
    return out


def codes(m, r, report, profile):
    idx = np.floor(2 * np.log2(m) + 0.5).clip(-36, 12) + 36
    contrast = np.floor(np.log2(r) + 0.5).clip(-3, 8) + 3
    return np.ravel_multi_index(
        (idx.astype(int), contrast.astype(int), report, profile), (49, 12, 5, 9)
    )


def extra_models(prior, q, contrast, flags, profile, v, table):
    m = np.exp(0.6 * np.log(prior[7][0]) + 0.4 * np.log(prior[1][0]))
    out = [(m, *probability(m, q))]
    choices = {}
    for family in range(4):
        idx = (
            np.where(contrast > 3, family + 3, family)
            if family < 3
            else np.full(len(m), 6)
        )
        correction = v[np.arange(len(m)), idx]
        for power in (0.5, 1.0):
            rate = m * np.exp(power * correction)
            weights = table[codes(rate, contrast, flags, profile)]
            upper = -np.expm1(-rate)
            p = upper * weights[:, min(2, family)]
            choices[(family, power)] = [(rate, p, np.log1p(-p))]
            if family == 2:
                for p in (
                    upper * weights[:, 0],
                    upper * weights[:, 1],
                    np.minimum(prior[7][1], rate),
                ):
                    choices[(family, power)].append((rate, p, np.log1p(-p)))
                choices[(family, power)].append((rate, upper, -rate))
    for power in (0.5, 1.0):
        out.extend(choices[(j, power)][0] for j in range(3))
    out.extend(choices[(3, power)][0] for power in (0.5, 1.0))
    for power in (0.5, 1.0):
        out.extend(choices[(2, power)][1:])
    return out


def score(mu, n, row):
    m, p, lv = row
    assert np.all((m > 0) & (p > 0) & (p <= (m + 1e-13)) & (p <= 1))
    z = n > 0
    log_ratio = np.log(m[z]) - np.log(mu[z])
    total = np.dot(n[z], log_ratio) + (mu - m).sum()
    brier = np.square(z - p).sum()
    binary = np.log(p[z]).sum() + lv[~z].sum()
    hits = np.argsort(-m, kind="stable")[:6520]
    b = np.digitize(p, EDGES)
    groups = np.column_stack(
        [np.bincount(b, weights=u, minlength=10) for u in (None, p, z)]
    )
    return np.r_[
        m.sum(),
        total,
        log_ratio.sum(),
        (n[z] - 1) @ log_ratio,
        brier,
        binary,
        n[hits].sum(),
        z[hits].sum(),
        groups.ravel(),
    ]


def check(y, h, rates, mark):
    effects, table = fit.tables(y, h)
    q = predict(mark, feature_grid(h))
    coef_error = max(compare(q, table, 1e-11), compare(rates, effects, 1e-11))
    x = o.previous.load(y)
    profile = 3 * ((x[:, 0] > np.log(0.00008)).astype(int) + (x[:, 0] > np.log(0.0005)))
    profile += (x[:, 12] > 0.12).astype(int) + (x[:, 12] > 0.45)
    with np.load(o.CACHE / f"scores-{h}-{y}.npz") as tape:
        wanted = tape["daily"][:, 0]
    err = 0.0
    caps = 0
    d, mu, _ = next(o.a.grids(h, y, full=False))
    assert d["t"] == o.a.daynum(y) and d["ends"] == d["t"] + h
    ratio = o.previous.ratios(y)
    rel = mu / (h * np.exp(x[:, 0]))
    steady, saved_profile = o.state(x)
    np.testing.assert_array_equal(steady, np.exp(x[:, 0]))
    np.testing.assert_array_equal(profile, saved_profile)

    def factors_for(part, raw):
        model = o.READ(o.a.OUT / f"models/{h}-{y}-{part}.json")
        assert model["lastBlock"] == y - 2
        log = o.c.oldfit.predict(model, raw)
        shrink = 0.25 if h == 30 or (part == "dynamic" and h > 1) else 1.0
        return np.exp(
            np.column_stack(
                (log["ridge"], log["cart"], log["mixed"], shrink * log["ridge"])
            )
        )

    fixed = factors_for("fixed", o.a.table("background", h, y)["x"].astype(float))
    for s in (0, 1):
        archive = o.a.dynamic(h, y, s)
        rec = archive[archive["day"] == d["t"]]
        factors = fixed.copy()
        factors[rec["cell"]] = factors_for("dynamic", rec["z"].astype(float) / 32)
        flags = flags_from_archive(rec, d["t"])
        np.testing.assert_array_equal(flags, o.reports(archive, d["t"]))
        del archive
        anchor = o.base(mu, factors, ratio, h, o.c.curves(h, y)[s])
        old, scale = previous_models(h, y, s, mu, factors, ratio)
        new = extra_models(old, scale, rel, flags, profile, rates, q)
        compare(new[0][0], anchor, 1e-11)
        n = o.a.actual(d)
        assert len(n) == N
        rebuilt = np.stack([score(mu, n, r) for r in old + new])
        for j in (11, 14):
            caps += int(np.count_nonzero(old[7][1] > (old + new)[j][0]))
        np.testing.assert_array_equal(rebuilt[:, 6:8], wanted[s, :, 6:8])
        np.testing.assert_array_equal(rebuilt[:, 8::3], wanted[s, :, 8::3])
        np.testing.assert_array_equal(rebuilt[:, 10::3], wanted[s, :, 10::3])
        err = max(err, compare(rebuilt, wanted[s]))
    print("checked", y, h, coef_error, err, caps, flush=True)
    return {
        "year": y,
        "days": h,
        "maxTableError": coef_error,
        "maxScoreError": err,
        "capped": caps,
    }


def block(y):
    assert any(y in years for years in PERIOD.values())
    rates, mark = coefficients(y)
    return [check(y, h, rates, mark) for h in DAYS]


def run(phase):
    verify(phase)
    with ProcessPoolExecutor(2) as pool:
        rows = [
            r for block_records in pool.map(block, PERIOD[phase]) for r in block_records
        ]
    o.SAVE(HERE / f"{phase}-issues.json", rows)


if __name__ == "__main__":
    run(sys.argv[1])
