"""Independently reconstruct first-issue sparse forecasts on every cell."""

from concurrent.futures import ProcessPoolExecutor
import hashlib
import json
from pathlib import Path
import sys

HERE = Path(__file__).resolve().parent
STUDY = HERE.parent
ROOT = STUDY.parents[1]
CACHE = ROOT / ".cache/makoto-local/v1"
PREV = ROOT / ".cache/makoto-first/v1"
LOCK = STUDY / "results/choice.json"
sys.path.insert(0, str(STUDY.parent / "makoto-horizons/audit"))
import reconstruct as integer  # noqa: E402
import numpy as np  # noqa: E402

source = integer.source
N = integer.N
SELECTION = (0, 1, 2, 5, 6, 7, 9, 10, 11)
BLOCKS = {
    "dev": (2010, 2012),
    "replay": tuple(range(2014, 2026, 2)),
    "extension": (2026,),
}
HORIZONS = (1, 7, 30)
METHODS = ("Mask", "Ridge", "Cart", "Makoto", "Shift", "Transfer")
COUNTS = [6, 7, *range(8, 38, 3), *range(10, 38, 3)]
DT = 6371.0


def sha(path):
    with path.open("rb") as f:
        return hashlib.file_digest(f, "sha256").hexdigest()


def read(path):
    return json.loads(path.read_bytes())


def require(ok, detail):
    if not ok:
        raise ValueError(detail)


def discrepancy(x, y):
    a = np.asarray(x) - np.asarray(y)
    peak = float(np.max(abs(a), initial=0.0))
    require(
        peak < 1e-6,
        ("arithmetic discrepancy", peak, np.unravel_index(np.abs(a).argmax(), a.shape)),
    )
    return peak


def before(events, day, delayed):
    age = day - events[:, 0]
    minimum = np.where(events[:, 3] < 3.5, 1.0, 0.25) if delayed else 0.0
    return events[(age > minimum) & (age <= 7.0)]


def centers():
    sinlat = np.repeat((2 * source.START + source.WIDTH) / N - 1.0, source.WIDTH)
    return np.arcsin(sinlat), np.radians(source.LONG)


def distance(lat, lon, latitude, longitude):
    delta = (
        np.sin(0.5 * (lat - latitude)) ** 2
        + np.cos(lat) * np.cos(latitude) * np.sin(0.5 * (lon - longitude)) ** 2
    )
    return 2 * DT * np.arcsin(np.sqrt(np.clip(delta, 0, 1)))


def spread(events, coord):
    """Latitude strip, followed by great-circle separation and normalization."""
    lat, lon = coord
    parts = []
    for t, x, y, mag in events:
        u, v = np.radians([x, y])
        i, j = lat.searchsorted([u - 101 / DT, u + 101 / DT])
        km = distance(lat[i:j], lon[i:j], u, v)
        chosen = np.flatnonzero(km <= 100)
        km = km[chosen]
        require(len(km) > 0, "no nearby centers")
        power = np.exp(-(km**2) / (2 * 29**2))
        power = power / power.sum() * (0.0015 * 10 ** (0.8 * (mag - 3.5)))
        parts.extend(
            (t, i + cell, k, mag, m)
            for cell, k, m in zip(chosen, km, power, strict=True)
        )
    return np.array(parts, dtype=float).reshape(-1, 5)


def predictors(spread_rows, day, h, mu, history):
    """Compute each cell's eight rounded inputs directly, without mixed-radix codes."""
    groups = {}
    for t, idx, km, mag, power in spread_rows:
        age = day - t
        require(0 < age <= 7, "nonhistorical trigger")
        groups.setdefault(int(idx), []).append((age, km, mag, power))
    ids = np.array(sorted(groups), dtype=int)
    fields = []
    for i in ids:
        age, km, mag, power = np.array(groups[i]).T
        influence = np.sum(np.log1p(h / (0.04 + age)) * power)
        fields.append(
            [
                min(8, np.rint(4 * np.log1p(influence / mu[i])) / 4),
                np.clip(np.rint(np.log2(mu[i] / h)), -22, 3),
                min(7, np.rint(np.log2(1 + 24 * min(age)))),
                np.rint(min(km) / 20),
                min(4, np.floor((max(mag) - 3) * 5 + 1e-8)),
                min(7, np.rint(np.log2(len(age)))),
                history[i],
                np.log2(h),
            ]
        )
    return ids, np.asarray(fields, dtype=float).reshape(-1, 8)


def offsets(model, raw):
    z = integer.units(raw, model)
    base = integer.linear(z, model["beta"]).clip(-1, 5)
    mask = integer.linear(z, model["masked"]["beta"])
    out = [mask, base]
    for key, components in (
        ("cart", ["cart"]),
        ("makoto", ["relu", "deep", "geometry"]),
    ):
        coef = model[key]
        adj = -integer.linear(z, coef["remove"])
        k = 0
        for axes, rule in zip(model["groups"], model["rules"], strict=True):
            for family in components:
                u, k = integer.evaluate(
                    rule[family], [z[i] for i in axes], coef["alpha"], k
                )
                adj += u
        require(k == len(coef["alpha"]), "feature count")
        out.append(base + adj.clip(-0.8, 0.8))
    return np.column_stack(out).clip(-0.7, 4.5)


def baseline(h, y, s, mu, n, shapes, params, cache):
    anchor = integer.first_day(h, y, s, mu, n, cache)[3]
    q = params["q"]
    a, k = params["parameters"][0]
    v = -q * anchor if h == 30 else -np.log1p(k * a * anchor) / k
    p = -np.expm1(v)
    first, extra = shapes
    v0 = v + np.log1p((1 - first) * p)
    rate = -np.expm1(v0) + (anchor - p) * extra
    return rate, v0, q


def measure(soon, n, rate, void):
    """No delta formulas. Recompute full likelihood terms and all rankings."""
    p = -np.expm1(void)
    capped = p > rate
    p[capped] = rate[capped]
    void[capped] = np.log1p(-p[capped])
    require(np.all((p > 0) & (p <= 1) & (p <= rate)), "invalid probability")
    return integer.measure(soon, n, rate, p, void)


def issue(y, h, old, model, shapes, windows, history):
    d, mu, _ = next(source.grids(h, y, False))
    t = d["t"]
    require(t == source.daynum(y), "wrong issue")
    n = source.actual(d)
    file = CACHE / f"new-{h}-{y}.npz"
    previous = PREV / f"scores-{h}-{y}.npz"
    with (
        np.load(file, allow_pickle=False) as tape,
        np.load(previous, allow_pickle=False) as prior,
    ):
        require(tape["t"][0] == prior["t"][0] == t, "time")
        np.testing.assert_array_equal(tape["labels"][0], prior["labels"][0])
        np.testing.assert_array_equal(tape["labels"][0, :2], [n.sum(), (n > 0).sum()])
        daily = tape["daily"][:, 0]
        support = tape["support"][:, 0]
        earlier = prior["daily"][:, 0][:, SELECTION]
        np.testing.assert_array_equal(daily[:, :9], earlier)
    report = {}
    cache = {}
    for s, name in enumerate(("revised", "delayed")):
        params = old[name][str(h)]["curves"][str(y)]
        rate, v, q = baseline(h, y, s, mu, n, shapes, params, cache)
        prior_base = measure(mu, n, rate, v.copy())
        prior_soon = measure(mu, n, mu, -q * mu)
        previous_error = max(
            discrepancy(prior_base, earlier[s, 5]),
            discrepancy(prior_soon, earlier[s, 0]),
        )
        design = np.zeros((N, 6))
        current, shift = windows[s]
        ids, x = predictors(current, t, h, mu, history)
        design[ids, :4] = offsets(model, x)
        shifted, moved = predictors(shift, t - 28, h, mu, history)
        design[shifted, 4] = offsets(model, moved)[:, 3]
        design[:, 5] = design[:, 3]
        supported = [
            len(ids),
            n[ids].sum(),
            rate[ids].sum(),
            (n[ids] > 0).sum(),
            len(current),
            -np.expm1(v[ids]).sum(),
        ]
        support_error = discrepancy(supported, support[s])
        np.testing.assert_array_equal(
            support[s, [0, 1, 3, 4]], np.asarray(supported)[[0, 1, 3, 4]]
        )
        output = list(earlier[s])
        for strength in (0.5, 1.0):
            for k, eta in enumerate(design.T):
                m0, log0 = (mu, -q * mu) if k == 5 else (rate, v)
                ratio = np.exp(eta * strength)
                output.append(measure(mu, n, m0 * ratio, log0 * ratio))
        test = np.vstack(output)
        require(test.shape == (21, 38), "shape")
        np.testing.assert_array_equal(test[:, COUNTS], daily[s][:, COUNTS])
        report[name] = dict(
            supported=len(ids),
            shifted=len(shifted),
            events=int(n[ids].sum()),
            earlierError=previous_error,
            supportError=support_error,
            maxByMethod=np.max(abs(test - daily[s]), axis=1).tolist(),
            error=discrepancy(test, daily[s]),
        )
    return dict(
        stamp=t,
        events=int(n.sum()),
        occupied=int((n > 0).sum()),
        digest=sha(file),
        control=sha(previous),
        checks=report,
    )


def block(y):
    phase = next(k for k, years in BLOCKS.items() if y in years)
    old = read(integer.PREVIOUS / f"results/{phase}.json")
    path = STUDY / f"results/fits/{y}.json"
    model = read(path)
    require(model["year"] == y and model["task"] == "local", "fit vintage")
    x = integer.spatial(y)
    shapes = []
    for head in ("first", "extra"):
        r = read(integer.WORK / f"results/fits/{y}-{head}.json")
        require(r["year"] == y and r["lastBlock"] == y - 2, "anchor clock")
        shapes.append(integer.new_ratios(r, x)[2])
    t = source.daynum(y)
    coord = centers()
    with np.load(CACHE / "catalog.npz", allow_pickle=False) as catalog:
        rows = catalog["x"]
        rows = rows[(rows[:, 0] >= t - 35) & (rows[:, 0] < t)]
    with np.load(CACHE / f"near-{y}.npz", allow_pickle=False) as data:
        history = data["history"]
        near = data["near"]
    windows = []
    peak = 0.0
    for s in (0, 1):
        pair = []
        for cutoff in (t, t - 28):
            events = before(rows, cutoff, s)
            rebuilt = spread(events, coord)
            expected = before(near, cutoff, s)
            np.testing.assert_array_equal(rebuilt[:, [0, 1, 3]], expected[:, [0, 1, 3]])
            peak = max(peak, discrepancy(rebuilt, expected))
            pair.append(rebuilt)
        windows.append(pair)
    result = {
        str(h): issue(y, h, old, model, shapes, windows, history) for h in HORIZONS
    }
    print("verified", y, "neighborhood error", peak, flush=True)
    return dict(fit=sha(path), spatialError=peak, issues=result)


def run(phase):
    checksum = sha(HERE / "PLAN.md")
    require(checksum == (HERE / "PLAN.sha256").read_text().split()[0], "plan")
    if phase != "dev":
        require((HERE / "dev.json").is_file(), "development first")
        state = read(LOCK)
        for file, value in state["digests"].items():
            require(sha(ROOT / file) == value, "changed choice input")
        if phase == "extension":
            require((HERE / "replay.json").is_file(), "replay first")
    years = BLOCKS[phase]
    require(
        all((CACHE / f"new-{h}-{y}.npz").is_file() for h in HORIZONS for y in years),
        "incomplete scores",
    )
    with ProcessPoolExecutor(2) as workers:
        result = dict(zip(map(str, years), workers.map(block, years), strict=True))
    doc = dict(
        plan=checksum,
        lock=sha(LOCK) if phase != "dev" else None,
        phase=phase,
        blocks=result,
    )
    source.exact(
        HERE / f"{phase}.json",
        (json.dumps(doc, allow_nan=False, separators=(",", ":")) + "\n").encode(),
    )


if __name__ == "__main__":
    run(sys.argv[1])
