"""Independent decoding and first-issue scoring of the four-variable search.

Requires the previous archive and new rolling tapes. No imports from
the new forecasting, scoring, fitting or decision modules.
"""

from concurrent.futures import ProcessPoolExecutor
from datetime import date
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys

for key in (
    "OPENBLAS_NUM_THREADS",
    "OMP_NUM_THREADS",
    "VECLIB_MAXIMUM_THREADS",
    "MKL_NUM_THREADS",
):
    os.environ[key] = "1"

import numpy as np  # noqa: E402

HERE = Path(__file__).resolve().parent
WORK = HERE.parent
ROOT = WORK.parents[1]
CACHE = ROOT / ".cache/makoto-horizons/v1"
PREVIOUS = ROOT / "research/reliability-next"
sys.path.insert(0, str(PREVIOUS))
import archive as source  # noqa: E402

N = 130392
AXES = (
    (0, 1, 2, 3),
    (0, 4, 5, 7),
    (0, 6, 8, 9),
    (0, 10, 11, 12),
    (0, 13, 14, 15),
    (0, 16, 17, 18),
    (1, 7, 12, 16),
    (5, 8, 17, 19),
)
PERIODS = {
    "dev": (2008, 2010, 2012),
    "replay": tuple(range(2014, 2026, 2)),
    "extension": (2026,),
}
HEADS = ("first", "extra", "direct")
FAMILIES = ("relu", "deep", "geometry")
CUTS = np.array([1e-6, 1e-5, 1e-4, 0.001, 0.01, 0.05, 0.1, 0.25, 0.5])
TOL = 1e-6
LOCK = WORK / "results/choice.json"


def read(p):
    return json.loads(p.read_bytes())


def digest(p):
    return hashlib.sha256(p.read_bytes()).hexdigest()


def require(ok, reason):
    if not ok:
        raise ValueError(reason)


def error(x, y, tol=TOL):
    err = float(np.max(np.abs(np.asarray(x) - y)))
    require(err <= tol, ("arithmetic", err, tol))
    return err


def authorized(phase):
    require(phase in PERIODS, phase)
    require(
        digest(HERE / "PLAN.md") == (HERE / "PLAN.sha256").read_text().split()[0],
        "plan changed",
    )
    if phase != "dev":
        require(LOCK.is_file(), "later forecast requires choice")
        subprocess.run(
            [sys.executable, "-B", WORK / "freeze.py", "check"], cwd=ROOT, check=True
        )


def units(x, r):
    """Standardized features in lattice units of 1/512."""
    s = np.asarray(r["sd"])
    require(
        x.ndim == 2 and len(s) == x.shape[1] == len(r["center"]) and np.all(s > 0),
        "scales",
    )
    raw = (np.float64(x) - r["center"]) / s
    require(np.all(np.isfinite(raw)), "predictors")
    return np.ascontiguousarray(
        np.clip(np.rint(raw * 32), -128, 128).T.astype(np.int64) * 16
    )


def linear(z, coef):
    require(len(coef) == len(z) + 1, "coefficient count")
    return coef[0] + sum(row * (b / 512) for row, b in zip(z, coef[1:], strict=True))


def lattice(v):
    k = v * 512
    require(k == int(k), "off lattice")
    return int(k)


def form(raw, cols):
    # Bias terms and all inputs are in 1/512 units, weights are integers.
    total = np.full(cols[0].shape, lattice(raw["b"]), dtype=np.int64)
    for w, v in zip(raw["w"], cols, strict=True):
        require(type(w) is int, "position weight")
        if w:
            total += v * w
    return total


def tree(node, cols, slots):
    if type(node) is int:
        require(node == len(slots), "leaf sequence")
        slots.append(node)
        return node
    a = form(node["a"], cols)
    if node["b"] is not None:
        a = np.maximum(a, form(node["b"], cols))
    test = 2 * a <= lattice(2 * node["cut"])
    return np.where(
        test, tree(node["left"], cols, slots), tree(node["right"], cols, slots)
    )


def evaluate(rule, cols, alpha, index):
    """Decode a proposal and consume only its activations or terminal weights."""
    value = np.zeros(len(cols[0]))
    if "units" in rule:
        state = list(cols)
        for unit in rule["units"]:
            require(index < len(alpha), "activation missing")
            hidden = np.maximum(0, form(unit, state))
            state.append(hidden)
            value += hidden * (alpha[index] / 512)
            index += 1
    elif rule["tree"] is not None:
        slots = []
        terminal = tree(rule["tree"], cols, slots)
        require(len(slots) + index <= len(alpha), "leaves missing")
        value += np.asarray(alpha)[index + terminal]
        index += len(slots)
    return value, index


def joint(record, z, kind):
    require(len(record["rules"]) == len(AXES), "group count")
    fit = record[kind]
    alpha = fit["alpha"]
    result = -linear(z, fit["remove"])
    j = 0
    for axes, group in zip(AXES, record["rules"], strict=True):
        cols = [z[i] for i in axes]
        for family in FAMILIES if kind == "makoto" else ("cart",):
            val, j = evaluate(group[family], cols, alpha, j)
            result += val
    require(j == len(alpha), ("extra columns", kind, j, len(alpha)))
    return np.clip(result, -0.32, 0.32)


def new_ratios(record, x):
    z = units(x, record)
    base = np.clip(linear(z, record["beta"]), -0.6, 0.6)
    eta = np.stack(
        [base, base + joint(record, z, "cart"), base + joint(record, z, "makoto")]
    )
    return np.exp(np.clip(0.65 * eta, -0.47, 0.47))


def old_ratios(record, x, attenuation):
    z = units(x, record)
    base = np.clip(linear(z, record["beta"]), -0.8, 0.8)
    terms = {k: np.zeros_like(base) for k in ("cart", *FAMILIES)}
    for pair in record["pairs"]:
        cols = [z[i] for i in pair["axes"]]
        for name, rule in pair["rules"].items():
            a = rule["alpha"]
            value, j = evaluate(rule["basis"], cols, a, 0)
            require(j == len(a), "earlier model dimensions")
            terms[name] += np.clip(value - linear(cols, rule["subtract"]), -0.3, 0.3)
    mixed = 0.4 * terms["deep"] + 0.3 * (terms["relu"] + terms["geometry"])

    def extra(v):
        return np.clip(base + 0.55 * np.clip(v, -0.55, 0.55), -0.8, 0.8)

    return np.exp(
        0.8 * np.stack((base, extra(terms["cart"]), extra(mixed), base * attenuation))
    )


def first_day(h, y, s, mu, n, issue_cache):
    def previous(part, x, attenuation):
        r = read(PREVIOUS / f"results/models/{h}-{y}-{part}.json")
        require(
            (r["year"], r["part"], r["horizon"], r["lastBlock"]) == (y, part, h, y - 2),
            "prior boundary",
        )
        return old_ratios(r, x, attenuation)

    if (h, y) not in issue_cache:
        x = source.table("background", h, y)
        np.testing.assert_array_equal(x["cell"], np.arange(N))
        issue_cache[h, y] = previous("fixed", x["x"], 0.25 if h == 30 else 1.0)
    ratios = issue_cache[h, y].copy()
    rec = source.dynamic(h, y, s)
    rows = rec[rec["day"] == source.daynum(y)]
    cells = rows["cell"]
    np.testing.assert_array_equal(rows["n"], n[cells])
    np.testing.assert_array_equal(rows["mu"], mu[cells])
    require(np.all(np.diff(cells.astype("i8")) > 0), "duplicate or scrambled row")
    ratios[:, cells] = previous(
        "dynamic", rows["z"].astype(float) / 32, 0.25 if h > 1 else 1.0
    )
    return mu * ratios


def spatial(y):
    with np.load(CACHE / f"spatial-{y}.npz", allow_pickle=False) as d:
        x = d["x"].astype(float)
        require(int(d["last"]) < source.daynum(y) - 2, "feature cutoff")
        require(x.shape == (N, 20), "feature dimensions")
    return x


def training(y):
    # Sum three sets of earlier sufficient statistics and moments independently.
    sums = np.zeros((3, 42))
    for b in range(2004, y, 2):
        x = spatial(b)
        with np.load(CACHE / f"mass-{b}.npz", allow_pickle=False) as d:
            a = d["mass"]
        require(a.shape == (N, 4) and np.all(a >= 0), "earlier mass")
        require(
            all(
                source.ledger(h, b)[-1]["ends"] <= source.daynum(y) for h in (1, 7, 30)
            ),
            "training overlap",
        )
        m1, m2, n1, n2 = a.T
        require(
            abs(
                float(n1.sum() + n2.sum())
                - sum(q["n"] for h in (1, 7, 30) for q in source.ledger(h, b)) / 3
            )
            < TOL,
            "training events",
        )
        for j, (m, n) in enumerate(((m1, n1), (m2, n2), (m1 + m2, n1 + n2))):
            sums[j, :2] += [m.sum(), n.sum()]
            sums[j, 2:22] += np.einsum("i,ij->j", m, x)
            sums[j, 22:] += np.einsum("i,ij,ij->j", m, x, x)
    return sums


def load_fit(y):
    x = spatial(y)
    stats = training(y)
    heads = []
    checked = {}
    for kind, previous in zip(HEADS, stats, strict=True):
        r = read(WORK / f"results/fits/{y}-{kind}.json")
        require(
            (r["year"], r["lastBlock"], r["head"], r["rows"])
            == (y, y - 2, kind, N * ((y - 2004) // 2)),
            "wrong fit",
        )
        mean = previous[2:22] / previous[0]
        sd = np.sqrt(np.maximum(0.0001, previous[22:] / previous[0] - mean**2))
        err = max(
            error(previous[:2], [r["expected"], r["observed"]]),
            error(mean, r["center"]),
            error(sd, r["sd"]),
        )
        heads.append(new_ratios(r, x))
        checked[kind] = dict(
            cart=len(r["cart"]["alpha"]),
            makoto=len(r["makoto"]["alpha"]),
            momentsError=err,
        )
    return np.asarray(heads), checked


def forecasts(mu, old, shapes, h, q, curves):
    # Reconstruct each occupied-cell probability and its log complement.
    def grouped(m, params):
        a, k = params
        return -np.log1p(k * a * m) / k

    for j, m in enumerate([mu, *old]):
        if j == 0 or (j == 4 and h == 30):
            void = -q * m
        else:
            void = grouped(m, curves[0 if j == 4 else j - 1])
        p = -np.expm1(void)
        yield m, p, void
    first, extra, direct = shapes
    require(np.all((shapes > 0.62) & (shapes < 1.61)), "ratio out of range")
    for separate in (True, False):
        for k in range(3):
            f = (first if separate else direct)[k]
            adjusted = p * ((1 - p) * f + p)
            rate = adjusted + (m - p) * extra[k] if separate else m * f
            # Positive survival factor. The retained log complement is
            # stable even if a very high probability rounds to one.
            complement = void + np.log((1 - p) + (2 - f) * p)
            clipped = rate < adjusted
            complement[clipped] = np.log1p(-rate[clipped])
            yield rate, np.minimum(rate, adjusted), complement


def measure(mu, n, rate, p, logvoid):
    z = n > 0
    require(
        np.all(np.isfinite(logvoid))
        and np.all((p > 0) & (p <= 1) & (p <= rate + 1e-12)),
        "invalid chance",
    )
    delta = np.log(rate[z]) - np.log(mu[z])
    hit = np.argsort(-rate, kind="stable")[:6520]
    observed = n[hit]
    bins = np.searchsorted(CUTS, p, side="right")
    table = np.vstack(
        [np.bincount(bins, weights=a, minlength=10) for a in (None, p, z)]
    ).T
    value = np.r_[
        rate.sum(),
        n[z] @ delta + mu.sum() - rate.sum(),
        delta.sum(),
        (n[z] - 1) @ delta,
        ((z - p) ** 2).sum(),
        np.log(p[z]).sum() + logvoid[~z].sum(),
        observed.sum(),
        np.count_nonzero(observed),
        table.ravel(),
    ]
    return value


def verify(h, y, ratios):
    day, mu, _ = next(source.grids(h, y, full=False))
    n = source.actual(day)
    phase = "dev" if y < 2014 else "replay" if y < 2026 else "extension"
    control = read(PREVIOUS / f"results/{phase}.json")
    target = CACHE / f"replay-{h}-{y}.npz"
    with np.load(target, allow_pickle=False) as d:
        require(
            d["t"][0] == day["t"] == (date(y, 1, 1) - date(1970, 1, 1)).days,
            "issue mismatch",
        )
        labels = d["labels"][0]
        occupied = n > 0
        error(
            labels,
            [
                n.sum(),
                occupied.sum(),
                mu.sum(),
                np.dot(n[occupied], np.log(mu[occupied])) - mu.sum(),
            ],
        )
        expected = d["daily"][:, 0]
        require(expected.shape == (2, 11, 38), "missing model or field")
    result = {}
    issue_cache = {}
    for i, s in enumerate(("revised", "delayed")):
        params = control[s][str(h)]["curves"][str(y)]
        old = first_day(h, y, i, mu, n, issue_cache)
        predicted = forecasts(mu, old, ratios, h, params["q"], params["parameters"])
        test = np.vstack([measure(mu, n, r, p, v) for r, p, v in predicted])
        counts = [6, 7, *range(8, 38, 3), *range(10, 38, 3)]
        np.testing.assert_array_equal(test[:, counts], expected[i][:, counts])
        result[s] = dict(
            count=error(test[:, :4], expected[i, :, :4]),
            brier=error(test[:, 4], expected[i, :, 4]),
            log=error(test[:, 5], expected[i, :, 5]),
            bands=error(test[:, 9::3], expected[i, :, 9::3]),
        )
    return dict(
        events=int(n.sum()),
        occupied=int(occupied.sum()),
        sha256=digest(target),
        errors=result,
    )


def block(y):
    require(y in range(2008, 2027, 2), "invalid fit window")
    require(y in PERIODS["dev"] or LOCK.is_file(), "late block before choice")
    ratios, checks = load_fit(y)
    record = {"fits": checks, "scores": {}}
    for h in (1, 7, 30):
        record["scores"][str(h)] = verify(h, y, ratios)
        print("Passed", h, y, flush=True)
    return record


def run(phase):
    authorized(phase)
    years = PERIODS[phase]
    with ProcessPoolExecutor(2) as pool:
        data = dict(zip(map(str, years), pool.map(block, years), strict=True))
    worst = max(
        v
        for b in data.values()
        for d in b["scores"].values()
        for z in d["errors"].values()
        for v in z.values()
    )
    result = dict(
        phase=phase,
        tolerance=TOL,
        maxError=worst,
        firstIssues=3 * len(years),
        cells=N,
        scenarios=2,
        methods=11,
        blocks=data,
    )
    out = HERE / f"{phase}.json"
    contents = (
        json.dumps(result, allow_nan=False, separators=(",", ":")) + "\n"
    ).encode()
    if out.exists():
        require(out.read_bytes() == contents, "changed audit")
    else:
        with out.open("xb") as file:
            file.write(contents)
    print("Maximum score discrepancy", worst)


if __name__ == "__main__":
    run(sys.argv[1])
