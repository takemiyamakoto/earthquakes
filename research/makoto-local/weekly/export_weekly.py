"""Export existing count forecasts only, without refitting or selecting a model."""

from contextlib import contextmanager
from datetime import date, timedelta
from math import fsum, log
from pathlib import Path
import sys
import numpy as np

HERE = Path(__file__).resolve().parent
SEQUENCE = HERE.parent / "sequence"
NEIGHBOR = HERE.parent / "neighborhood"
sys.path.insert(0, str(SEQUENCE))
import example as ex  # noqa: E402
import seal_sequence  # noqa: E402

t = ex.t
sys.path.insert(0, str(NEIGHBOR))
import circles  # noqa: E402

for mod, path in ((ex, SEQUENCE), (circles, NEIGHBOR)):
    if Path(mod.__file__).resolve().parent != path:
        raise ImportError("Wrong historical study")
TARGET = "sequence-half-makoto"
BASE = "halfMakoto"
METHODS = (
    "Soon",
    BASE,
    "oldMakoto",
    "sequence-half-ridge",
    "sequence-half-cart",
    TARGET,
    "sequence-half-noHistory",
    "adaptiveRegional",
    "adaptiveDirect",
)
GROUPS = (
    "Linear ridge",
    "Rate and recent activity",
    "Magnitude and recency",
    "One-day and weekly changes",
    "Four- and twelve-week changes",
    "Earlier weekly reports",
    "Count error and acceleration",
    "Count error and persistence",
)
EPOCH = date(1970, 1, 1)


def cells():
    flat, starts = circles.members()
    bounds = np.r_[starts[circles.N :], len(flat)]
    selected = [flat[i:j] for i, j in zip(bounds[:-1], bounds[1:], strict=True)]
    assert len(selected) == 24 and all((np.diff(z) > 0).all() for z in selected)
    lat = np.repeat(
        np.rad2deg(np.arcsin((2.0 * t.a.START + t.a.WIDTH) / t.N - 1)), t.a.WIDTH
    )
    return selected, [
        [dict(id=int(j), lat=float(lat[j]), lon=float(t.a.LONG[j])) for j in ix]
        for ix in selected
    ]


def signed_counts(m, b, terms):
    # Common clipping has already been allocated in the per-cell log terms.
    diff = m - b
    logratio = np.log1p(diff / b)
    multiplier = np.divide(diff, logratio, out=b.copy(), where=logratio != 0)
    result = terms * multiplier[:, None]
    np.testing.assert_allclose(result.sum(axis=1), diff, atol=1.0e-12, rtol=1.0e-12)
    return result


def gain(rates, y):
    return fsum(int(n) * log(m / b) + b - m for (b, m), n in zip(rates, y, strict=True))


def select(weeks):
    order = sorted(
        (v, i, j) for i, week in enumerate(weeks) for j, v in enumerate(week)
    )

    def case(k):
        v, i, j = order[k]
        return [i, j, float(v)]

    return dict(worst=case(0), typical=case((len(order) - 1) // 2), best=case(-1))


@contextmanager
def immutable_tapes():
    # The frame helper normally loads these same, immutable source arrays
    # on each call. Memoize them while walking through all 50 weeks.
    source = t.r.source
    load = ex.sr.load
    curves = t.c.curves
    values = tuple(source(7, 2026))
    scores = [load(7, 2026, i) for i in (0, 1)]
    theta = curves(7, 2026)

    def fixed(h, y, value):
        if (h, y) != (7, 2026):
            raise ValueError("Only weekly 2026 inputs")
        return value

    try:
        t.r.source = lambda h, y: iter(fixed(h, y, values))
        ex.sr.load = lambda h, y, i: fixed(h, y, scores[i])
        t.c.curves = lambda h, y: fixed(h, y, theta)
        yield
    finally:
        t.r.source = source
        ex.sr.load = load
        t.c.curves = curves


def reduce_one(frame, idx):
    assert set(frame["forecasts"]) == set(METHODS)
    forecasts = frame["forecasts"]
    b = forecasts[BASE]
    m = forecasts[TARGET]
    dynamic = frame["cells"]
    contributions = np.zeros((len(b), len(GROUPS)))
    contributions[dynamic] = signed_counts(m[dynamic], b[dynamic], frame["terms"])
    terms = []
    city = []
    maps = []
    counts = []
    full = []
    for ix in idx:
        values = [float(forecasts[k][ix].sum()) for k in METHODS]
        y = frame["observed"][ix].astype(int).tolist()
        block = np.column_stack((forecasts["Soon"][ix], m[ix]))
        full.append(gain(block, y))
        rounded = [[float(f"{z:.12g}") for z in pair] for pair in block]
        signed = contributions[ix].sum(0)
        np.testing.assert_allclose(
            signed.sum(), m[ix].sum() - b[ix].sum(), atol=1.0e-12, rtol=0
        )
        terms.append([float(f"{v:.12g}") for v in signed])
        city.append([float(f"{v:.12g}") for v in values])
        maps.append(rounded)
        counts.append(y)
    return city, terms, maps, counts, full


def export():
    seal_sequence.check()
    assert (
        t.c.digest(HERE / "RULES.md") == (HERE / "RULES.sha256").read_text().split()[0]
    )
    panel = t.c.read(NEIGHBOR / "panel.json")
    weekly = panel["horizons"]["7"]
    ledger = t.a.ledger(7, 2026)
    assert (
        len(ledger) == 50
        and panel["cities"] == circles.CITIES
        and panel["radiusKm"] == 150
    )
    dates = [str(EPOCH + timedelta(days=d["t"])) for d in ledger]
    assert weekly["dates"] == dates
    idx, locations = cells()
    exact = circles.outcomes(2026, 7, ledger)[:, circles.N :].astype(int).tolist()
    assert exact == weekly["counts"]
    result = dict(
        radiusKm=150,
        days=7,
        cities=circles.CITIES,
        gridCells=[len(a) for a in idx],
        dates=dates,
        counts=exact,
        methods=METHODS,
        groups=GROUPS,
        terms={},
        cases={},
        sources={
            str(p.relative_to(HERE.parent)): t.c.digest(p)
            for p in (
                SEQUENCE / "SHA256SUMS",
                SEQUENCE / "results/model-2026.json",
                SEQUENCE / "results/extension.json",
                NEIGHBOR / "panel.json",
                NEIGHBOR / "cities.json",
            )
        },
    )
    maps = dict(methods=["Soon", TARGET], cells=locations, counts=[])
    with immutable_tapes():
        for i, mode in enumerate(t.SCENARIOS):
            result[mode] = []
            result["terms"][mode] = []
            maps[mode] = []
            high = []
            compact = []
            for k, d in enumerate(ledger):
                frame = ex.frame(k, 7, i)
                assert (frame["t"], frame["ends"]) == (d["t"], d["ends"])
                city, terms, blocks, labels, full = reduce_one(frame, idx)
                if not i:
                    maps["counts"].append(labels)
                else:
                    assert labels == maps["counts"][k]
                # Independent agreement with the neighborhood Poisson rows.
                for j, key in ((0, "soonPoisson"), (1, "statePoisson")):
                    v = -np.expm1(-np.asarray(city)[:, j])
                    prior = np.asarray(weekly[mode][k])[:, panel["methods"].index(key)]
                    np.testing.assert_allclose(v, prior, atol=1.0e-8, rtol=0)
                result[mode].append(city)
                result["terms"][mode].append(terms)
                maps[mode].append(blocks)
                high.append(full)
                compact.append(
                    [gain(block, y) for block, y in zip(blocks, labels, strict=True)]
                )
                if k % 10 == 0:
                    print(mode, k, flush=True)
            a, b = select(high), select(compact)
            for key in b:
                assert a[key][:2] == b[key][:2]
                assert abs(a[key][2] - b[key][2]) < 1.0e-9
            result["cases"][mode] = b
    t.c.save(HERE / "results.json", result)
    t.c.save(HERE / "maps.json", maps)
    print(result["cases"])


if __name__ == "__main__":
    export()
