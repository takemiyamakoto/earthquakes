"""Reconstruct the previous study's fitted rates. All writes stay here."""

from pathlib import Path
import sys
import numpy as np

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
OUT = HERE / "results"
TMP = ROOT / ".cache/makoto-placement/v1"
SIX = HERE.parent / "makoto-local"
sys.path.insert(0, str(SIX / "sequence"))
import trail as t  # noqa: E402
import learner as seq  # noqa: E402
import coverage_path as cov  # noqa: E402
import sequence_report as sr  # noqa: E402

a = t.a
N = t.N
DAYS = t.DAYS
MODES = t.SCENARIOS
PHASES = t.PHASES
read, save, digest = t.c.read, t.c.save, t.c.digest


def storage(y):
    return t.CACHE if y in (2012, 2026) else TMP / "rows"


def prepare(y):
    if y not in PHASES["replay"]:
        raise ValueError(y)
    old = t.CACHE
    try:
        t.CACHE = storage(y)
        t.prepare(y)
    finally:
        t.CACHE = old


def rows(h, y, s):
    path = storage(y) / t.path(h, y, s).name
    with np.load(path) as z:
        data = z["rows"]
    if data.dtype != t.DT:
        raise ValueError(path)
    return data


if __name__ == "__main__" and sys.argv[1] == "prepare":
    (TMP / "rows").mkdir(exist_ok=True, parents=True)
    t.c.parallel(prepare, PHASES["replay"], 3)


def frames(h, y):
    if h not in DAYS or y not in range(2012, 2027, 2):
        raise ValueError("block")
    steady, _ = t.o.state(t.o.previous.load(y))
    rates, _ = t.activity.tables(y, h)
    f = cov.fields(y, h, rates, steady, t.o.previous.ratios(y))
    theta = t.c.curves(h, y)
    lookup = seq.compile_lookups(read(seq.modelpath(y)))
    case = []
    for s in (0, 1):
        raw = a.dynamic(h, y, s)
        data = rows(h, y, s)
        delta = np.empty((len(raw), 3))
        for j in range(0, len(raw), 65536):
            sl = slice(j, j + 65536)
            delta[sl] = np.exp(seq.adjustments(data[sl], lookup)[:, :3])
        fit = read(a.OUT / f"models/{h}-{y}-dynamic.json")
        coeff = np.empty(len(raw))
        for j in range(0, len(raw), 65536):
            sl = slice(j, j + 65536)
            x = t.c.oldfit.standardized(raw["z"][sl].astype(float) / 32, fit)
            b = t.c.oldfit.design(x) @ fit["beta"]
            coeff[sl] = np.exp((0.8 if h == 1 else 0.2) * np.clip(b, -0.8, 0.8))
        case.append((raw, data, delta, coeff))
    check = [sr.load(h, y, s)[3] for s in (0, 1)]
    for k, (d, soon) in enumerate(t.r.source(h, y)):
        n = a.actual(d).astype(float)
        anchor = soon * f[:, 1]
        hot = soon > 3 * h * steady
        power = (soon * f[:, 0]) ** 0.4 * np.where(hot, f[:, 6], f[:, 5])
        scenarios = []
        for s, (raw, data, delta, coeff) in enumerate(case):
            sl = t.slices(raw, d["t"])
            ids = raw["cell"][sl]
            b = anchor.copy()
            b[ids] = soon[ids] * coeff[sl]
            q = t.c.p0(h, b, theta[s])
            prob = q + q * (1 - q) * (f[:, 2] - 1)
            two = prob + (b - q) * f[:, 3]
            activity = two**0.6 * power
            activity[ids] = data["mass"][sl]
            result = dict(p=prob, activity=activity, two=two)
            for j, key in enumerate(("ridge", "cart", "sequence")):
                m = activity.copy()
                m[ids] *= delta[sl, j]
                result[key] = m
            names = [
                "oldMakoto",
                "halfMakoto",
                "sequence-half-ridge",
                "sequence-half-cart",
                "sequence-half-makoto",
            ]
            values = [
                result[k] for k in ["two", "activity", "ridge", "cart", "sequence"]
            ]
            ref = check[s][k, [sr.NAMES.index(key) for key in names]]
            nonzero = n > 0
            baseline = soon.sum()
            totals = np.array(
                [
                    [
                        m.sum(),
                        n[nonzero] @ np.log(m[nonzero] / soon[nonzero])
                        + baseline
                        - m.sum(),
                    ]
                    for m in values
                ]
            )
            np.testing.assert_allclose(totals, ref[:, :2], atol=1e-8, rtol=0)
            scenarios.append(result)
        yield d, soon, n, scenarios


if __name__ == "__main__" and sys.argv[1] == "check":
    for y in (2012, 2026):
        for h in DAYS:
            d, soon, n, pair = next(frames(h, y))
            print(h, y, d["n"], soon.sum(), pair[0]["sequence"].sum(), flush=True)
