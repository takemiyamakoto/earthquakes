"""Reconstruct the locked 30-day forecasts and account for their score changes."""

from datetime import date, timedelta
from pathlib import Path
import sys
import io
from concurrent.futures import ProcessPoolExecutor
import numpy as np

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
CACHE = ROOT / ".cache/makoto-first/v1/why"
OLD = ROOT / "research/makoto-horizons"
sys.path.insert(0, str(OLD))
import common as c  # noqa: E402
from common import a  # noqa: E402
import replay  # noqa: E402
from learn import ratios  # noqa: E402

YEARS = tuple(range(2014, 2026 + 1, 2))
SEAL = "811b0c98fa03a3a14e4705f9488b75a915cabc5daaadc288e5bc92ada788cba8"
PLAN = "81029b989d8db5ebe43bfe9d989ffc1c39856c0ba904c25c9b131e928e483fb6"
NODES = ("prior", "conversion", "shrinkDynamic", "anchor", "matched", "makoto")
ARCHIVE = {0: "priorRidge", 3: "anchor", 4: "separate-ridge", 5: "separate-makoto"}
REFERENCES = (0, 4)
CUTS = np.array([1e-6, 1e-5, 1e-4, 0.001, 0.01, 0.05, 0.1, 0.25, 0.5])
ORIGIN = date(1970, 1, 1)
REG = a.regions()
NR = int(REG.max() + 1)
LAT = np.repeat(np.degrees(np.arcsin((2 * a.START + a.WIDTH) / a.N - 1)), a.WIDTH)
XYZ = np.column_stack(
    [
        np.cos(np.radians(LAT)) * np.cos(np.radians(a.LONG)),
        np.cos(np.radians(LAT)) * np.sin(np.radians(a.LONG)),
        np.sin(np.radians(LAT)),
    ]
)


def path(year):
    assert year in YEARS
    return CACHE / f"block-{year}.npz"


def verify():
    assert c.digest(HERE / "PLAN.md") == PLAN
    assert c.digest(c.LOCK) == SEAL and c.read(c.LOCK)["winner"] == "separate"
    assert np.unique(REG).size == NR and len(XYZ) == a.N


def day(t):
    return str(ORIGIN + timedelta(days=int(t)))


def gain(n, old, new):
    return n * np.log(new / old) + old - new


def dual(p, logvoid, m, first, repeat):
    delta = first - 1
    adjusted = p + p * (1 - p) * delta
    return adjusted + (m - p) * repeat, adjusted, logvoid + np.log1p(-p * delta)


def forecasts_for_issue(mu, source, t, weights, pars):
    # Datasets use aligned daily log corrections and one fixed fit per block.
    _, rec, _ = source
    prior = c.factor(source, t)
    i, j = rec["day"].searchsorted([t, t + 1])
    dynamic = np.zeros(len(mu), dtype=bool)
    dynamic[rec["cell"][i:j]] = True
    base = mu * prior[:, 0]
    anchor = mu * prior[:, 3]
    np.testing.assert_allclose(prior[:, 0] ** 0.25, prior[:, 3], atol=1e-13, rtol=0)
    intermediate = np.where(dynamic, anchor, base)
    q, amp, k = pars[:3]
    log0 = -np.log1p(k * amp * base) / k
    parts = [(base, -np.expm1(log0), log0)]
    for m in (base, intermediate, anchor):
        parts.append((m, -np.expm1(-q * m), -q * m))
    p, logvoid = parts[3][1:]
    for idx in (0, 2):
        parts.append(dual(p, logvoid, anchor, weights[:, idx], weights[:, idx + 3]))
    assert all(
        np.all((p > 0) & (p <= 1) & (p < m) & np.isfinite(m) & (logp0 < 0))
        for m, p, logp0 in parts
    )
    return parts, dynamic


def binary(z, p, lv):
    return np.where(z, np.log(p), lv)


def metrics(n, z, mu, forecast):
    m, p, lv = forecast
    shift = np.log(m[z] / mu[z])
    penalty = mu.sum() - m.sum()
    first = shift.sum()
    repeat = (n[z] - 1) @ shift
    ll = binary(z, p, lv).sum()
    se = np.square(z - p).sum()
    # Check capture on the exact full ranking. Resolve boundary ties by cell ID.
    k = 6520
    edge = np.partition(m, len(m) - k)[len(m) - k]
    above = m > edge
    tied = np.flatnonzero(m == edge)[: k - np.count_nonzero(above)]
    hits = n[above].sum() + n[tied].sum()
    cells = z[above].sum() + z[tied].sum()
    bands = np.searchsorted(CUTS, p, side="right")
    buckets = np.column_stack(
        [np.bincount(bands, weights=v, minlength=10) for v in (None, p, z)]
    )
    assert buckets[:, 0].sum() == len(n) and buckets[:, 2].sum() == z.sum()
    conditional = (m[z] - p[z]) / p[z]
    extra = (n[z] - 1) @ np.log(conditional) - conditional.sum()
    world = n.sum() * np.log(m.sum() / mu.sum()) + penalty
    return np.r_[
        m.sum(),
        first + repeat + penalty,
        first,
        repeat,
        se,
        ll,
        hits,
        cells,
        buckets.ravel(),
        extra,
        world,
    ]


def allocate(n, old, new):
    # Average both replacement orders. A hybrid count adds one forecast's
    # occurrence probability to the other's nonnegative expected extras.
    m0, p0, _ = old
    m1, p1, _ = new
    cf = p1 + (m0 - p0)
    cr = p0 + (m1 - p1)
    first = 0.5 * (gain(n, m0, cf).sum() + gain(n, cr, m1).sum())
    repeat = 0.5 * (gain(n, m0, cr).sum() + gain(n, cf, m1).sum())
    assert abs(first + repeat - gain(n, m0, m1).sum()) < 1e-9
    return first, repeat


def within(index):
    return XYZ @ XYZ[index] >= np.cos(300.0 / 6371.0)


def coordinate(i):
    return dict(cell=i, lat=float(LAT[i]), lon=float(a.LONG[i]), region=int(REG[i]))


def details(n, z, forecasts, dynamic, mu, g, i):
    mask = within(i)
    return dict(
        **coordinate(i),
        n=int(n[i]),
        dynamic=bool(dynamic[i]),
        soon=float(mu[i]),
        change=float(g[i]),
        nearby=dict(
            cells=int(mask.sum()),
            events=int(n[mask].sum()),
            occupied=int(z[mask].sum()),
            change=float(g[mask].sum()),
        ),
        values={
            k: [float(m[i]), float(p[i])]
            for k, (m, p, _) in zip(NODES, forecasts, strict=True)
        },
    )


def contrast(n, z, mu, forecasts, dynamic, r, extension):
    m, p, lv = forecasts[r]
    u, v, w = forecasts[-1]
    delta = np.log(u / m)
    change = n * delta + (m - u)
    # Each population and rate bin uses the same Soon membership.
    g = np.searchsorted([0.001, 0.01, 0.1, 1], mu, side="right")
    a0 = dynamic.astype(int)
    log = binary(z, v, w) - binary(z, p, lv)
    extra = np.zeros(len(n))
    x = (m[z] - p[z]) / p[z]
    y = (u[z] - v[z]) / v[z]
    extra[z] = gain(n[z] - 1, x, y)
    by = np.stack(
        [
            np.r_[
                np.bincount(a0, weights=t, minlength=2),
                np.bincount(g, weights=t, minlength=5),
            ]
            for t in (
                None,
                n,
                z,
                change,
                z * delta,
                (n - z) * delta,
                m - u,
                log,
                extra,
                m,
                u,
                p,
                v,
            )
        ],
        axis=1,
    )
    assert abs(by[:2, 3].sum() - by[2:, 3].sum()) < 1e-7
    high = p >= 0.5
    fixed = [high.sum(), p[high].sum(), v[high].sum(), z[high].sum()]
    regional = np.column_stack(
        [np.bincount(REG, weights=o, minlength=NR) for o in (n, change, log)]
    )
    influential = []
    if extension:
        for i in (int(np.argmin(change)), int(np.argmax(change))):
            influential.append(details(n, z, forecasts, dynamic, mu, change, i))
    return by, fixed, regional, influential


def run_block(y):
    verify()
    assert y in YEARS
    weights = ratios(y)
    par = replay.params(30, y)
    setup = [c.old(30, y, s, True) for s in (0, 1)]
    with np.load(replay.path(30, y)) as f:
        t = f["t"]
        old = f["daily"]
        labels = f["labels"]
        areas = f["areas"]
        quarters = f["quarters"]
    issues = len(t)
    raw = np.zeros((2, issues, len(NODES), 40))
    stages = np.zeros((2, issues, 2, 2))
    strata = np.zeros((2, issues, 2, 7, 13))
    high = np.zeros((2, issues, 2, 4))
    regions = np.zeros((2, issues, 2, NR, 3))
    examples = []
    worst = 0.0
    for j, (issue, mu, _) in enumerate(a.grids(30, y, full=False)):
        assert issue["t"] == t[j] and issue["ends"] == t[j] + 30
        n = a.actual(issue)
        z = n > 0
        np.testing.assert_allclose(
            [n.sum(), z.sum(), mu.sum(), n[z] @ np.log(mu[z]) - mu.sum()],
            labels[j],
            atol=1e-7,
            rtol=0,
        )
        for s, source in enumerate(setup):
            forecasts, dynamic = forecasts_for_issue(mu, source, t[j], weights, par[s])
            for k, f in enumerate(forecasts):
                out = raw[s, j, k]
                out[:] = metrics(n, z, mu, f)
                if k in ARCHIVE:
                    ref = old[s, j, replay.NAMES.index(ARCHIVE[k])]
                    err = float(np.max(abs(ref - out[:38])))
                    worst = max(worst, err)
                    if not err < 1e-7:
                        raise ValueError((y, s, j, k, err, ref - out[:38]))
            for q in (0, 1):
                stages[s, j, q] = allocate(n, forecasts[3 + q], forecasts[4 + q])
                r = REFERENCES[q]
                strata[s, j, q], high[s, j, q], regions[s, j, q], cases = contrast(
                    n, z, mu, forecasts, dynamic, r, y == 2026
                )
                if cases:
                    examples.append(dict(j=j, s=s, q=q, cases=cases))
                np.testing.assert_allclose(
                    strata[s, j, q, :2, 3].sum(),
                    raw[s, j, 5, 1] - raw[s, j, r, 1],
                    atol=1e-7,
                    rtol=0,
                )
    for k, quarter in enumerate(quarters):
        ix = (t / 91.3125).astype(int) == quarter
        for q, r in enumerate(REFERENCES):
            src = (
                areas[:, k, :, 1 + replay.NAMES.index(ARCHIVE[5])]
                - areas[:, k, :, 1 + replay.NAMES.index(ARCHIVE[r])]
            )
            err = float(np.max(abs(regions[:, :, q, :, 1][:, ix].sum(1) - src)))
            assert err < 1e-7, (y, k, q, err)
            worst = max(worst, err)
    b = io.BytesIO()
    np.savez_compressed(
        b,
        t=t,
        labels=labels,
        raw=raw,
        stages=stages,
        strata=strata,
        high=high,
        regions=regions,
        worst=worst,
    )
    a.exact(path(y), b.getvalue())
    if examples:
        a.save(CACHE / "cases.json", examples)
    diffs = raw[:, :, -1, 1].sum(1)[:, None] - raw[:, :, list(REFERENCES), 1].sum(1)
    print(y, issues, worst, diffs.tolist(), flush=True)


if __name__ == "__main__":
    CACHE.mkdir(parents=True, exist_ok=True)
    with ProcessPoolExecutor(2) as pool:
        list(pool.map(run_block, reversed(YEARS)))
