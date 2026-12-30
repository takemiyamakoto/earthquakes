"""Can past local history explain an ocean timing change in the same places?

Run loading cycle-input first. No catalog or per-event records are published.
Only NumPy is needed, from the existing ocean preparation environment.
"""
import hashlib
import json
from pathlib import Path

import numpy as np

ROOT = Path(__file__).resolve().parents[1]
STUDY = ROOT / "research" / "loading"
PLAN = hashlib.sha256((STUDY / "cycle-plan.md").read_bytes()).hexdigest()
DRAWS = 1999
REGIMES = ("extensional", "strike_slip", "compressional", "mixed", "unknown")
AGES = ("under_2_years", "2_to_5_years", "5_to_10_years", "no_match")
PHASES = ("under_half", "half_to_one", "one_or_more", "unknown")


def read(path):
    rows, digest = [], hashlib.sha256()
    with path.open("rb") as f:
        for line in f:
            v = json.loads(line)
            if "count" in v:
                if f.read() or v != {"plan_sha256": PLAN, "count": len(rows), "sha256": digest.hexdigest()}:
                    raise ValueError("stale or corrupted cycle input")
                return rows
            digest.update(line)
            rows.append(v)
    raise ValueError("incomplete cycle input")


def grid(lat, lon):
    """Integer-centered 1° cells nested in 5° areas, including across ±180°."""
    y = np.floor(lat + .5).astype(int) + 90
    x = np.floor(lon + .5).astype(int) % 360
    return 360 * y + x, 72 * ((y + 2) // 5) + ((x + 2) // 5) % 72


def history_features(h):
    age, ratio, large = h["age_days"], h["elapsed"], h["large_age_days"]
    # Missing values have their own indicators. A long censored age must
    # never become an observed interval in the normalized clock.
    return [age is not None, h["log_age"] or 0., np.log1p(h["episodes"]),
            ratio is not None, np.log1p(ratio or 0.), large is not None,
            np.log1p((large or 0.) / 30.)]


def regime_features(r):
    if r is None:
        return [0.] * 8
    return [*(r["class"] == i for i in range(4)), r["vertical"], r["alignment"],
            r["coherence"], r["variability"]]


class Data:
    def __init__(self, rows):
        def col(name):
            return np.array([r[name] for r in rows])

        self.year = col("year")
        self.era = (self.year > 1999).astype(int) + (self.year > 2013)
        self.period = (self.era == 1).astype(int)
        self.side = (col("depth") > 70).astype(int)
        self.cell, self.area = grid(col("lat"), col("lon"))
        self.track = col("track")
        if (self.track.shape != (len(rows), 127) or not np.isfinite(self.track).all()
                or np.abs(self.track.mean(axis=1)).max() > 1e-6):
            raise ValueError("invalid centered timing tracks")
        self.y = self.track[:, 0]
        self.rms = np.sqrt(np.mean(self.track**2, axis=1))
        self.z = np.divide(self.y, self.rms, out=np.zeros_like(self.y), where=self.rms > 0)
        self.old = col("previous")
        self.aligned = col("aligned").astype(float)
        self.free = col("free")
        self.fault = col("fault")
        self.depth = col("depth")
        self.base = np.column_stack([col("mw"), self.depth, self.free, self.rms,
                                     self.rms**2, *(self.fault == i for i in range(3))])
        self.regime = np.array([regime_features(r["regime"]) for r in rows], dtype=float)
        self.classes = np.array([r["regime"]["class"] if r["regime"] else 4 for r in rows])
        self.clocks = {}
        for key in ("history", "recent"):
            self.clocks[key] = np.array([history_features(r[key]) if r[key] else [np.nan]*7 for r in rows])
        h = [r["history"] or {} for r in rows]
        self.age = np.array([np.searchsorted([2., 5.], v["age_days"] / 365.25, side="right")
                             if v.get("age_days") is not None else 3 for v in h])
        self.phase = np.array([np.searchsorted([.5, 1.], v["elapsed"], side="right")
                               if v.get("elapsed") is not None else 3 for v in h])
        self.valid = self.year >= 1986
        complete = np.isfinite(self.clocks["history"]).all(axis=1)
        if not np.array_equal(self.valid, complete) or not np.array_equal(self.valid, np.isfinite(self.aligned)):
            raise ValueError("missing prior decade or early history treated as complete")

    def features(self, key="history"):
        r, h = self.regime, self.clocks[key]
        return {"controls": self.base, "regime": np.column_stack([self.base, r]),
                "recurrence": np.column_stack([self.base, h]),
                "both": np.column_stack([self.base, r, h]),
                "interaction": np.column_stack([self.base, r, h, r[:, 4]*h[:, 1], r[:, 5]*h[:, 4]])}


def ranges(x):
    return np.percentile(x, [2.5, 97.5], axis=0).T.tolist()


def bootstrap(ids, weight):
    """Each row holds normalized cell weights for one spatial draw."""
    _, inv = np.unique(ids, return_inverse=True)
    n = int(inv.max()) + 1
    rng = np.random.default_rng(37121)
    scale = rng.multinomial(n, np.full(n, 1. / n), DRAWS)[:, inv] * weight
    return scale / scale.sum(axis=1, keepdims=True)


class Panel:
    """Shared map, sorted columns by period, then [shallow, deep]."""
    def __init__(self, d, keep, period, periods=2, resample=True):
        self.n_events = len(keep)
        self.columns = 2 * periods
        self.sign = np.zeros(self.columns)
        self.sign[:2] = [1., -1.]
        self.sign[-2:] = [-1., 1.]
        self.years_in_scope = np.unique(d.year[keep])
        group = 2 * period + d.side
        ids, inv = np.unique(d.cell, return_inverse=True)
        code = inv * self.columns + group
        pairs = np.bincount(code[keep], minlength=len(ids)*self.columns).reshape(-1, self.columns)
        common = pairs.min(axis=1) > 0
        self.counts = pairs[common]
        self.cells = ids[common]
        self.index = np.flatnonzero(keep & common[inv])
        self.group = group[self.index]
        self.cell_index = np.searchsorted(self.cells, d.cell[self.index])
        self.code = self.cell_index * self.columns + self.group
        self.size = len(self.cells)
        if not self.size:
            return
        self.areas = np.empty(self.size, dtype=int)
        self.areas[self.cell_index] = d.area[self.index]
        self.weight = 1. / (1. / self.counts).sum(axis=1)
        self.weight /= self.weight.sum()
        if resample:
            self.draws = bootstrap(self.areas, self.weight)

    def means(self, v):
        # A scalar or a vector per catalog row. Only the selected rows enter.
        out = np.zeros((self.size*self.columns, *v.shape[1:]))
        np.add.at(out, self.code, v[self.index])
        return (out / self.counts.reshape((-1,) + (1,)*(v.ndim - 1))).reshape(
            self.size, self.columns, *v.shape[1:])

    def contrasts(self, v):
        m = self.means(v)
        return m[:, -2:] - m[:, :2]

    def change(self, v):
        x = self.contrasts(v)
        return x[:, 1] - x[:, 0]

    @property
    def change_matrix(self):
        out = np.zeros((self.size, self.n_events))
        out[self.cell_index, self.index] = (self.sign[self.group]
                                            / self.counts.ravel()[self.code])
        return out

    def describe(self, v):
        m = self.means(v)
        gaps = m[:, 1::2] - m[:, ::2]
        transition = gaps[:, -1] - gaps[:, 0]
        return {"means": (self.weight @ m).tolist(), "gaps": (self.weight @ gaps).tolist(),
                "change": self.weight @ transition,
                "spatial_95": ranges(self.draws @ transition) if len(set(self.areas)) > 1 else None}

    def info(self):
        return {"cells": self.size, "areas": len(set(self.areas)),
                "events": self.counts.sum(axis=0).tolist(),
                "effective_cells": 1./(self.weight @ self.weight)}

    def years(self, d, v):
        """Resample years within each era. Recompute support and harmonic weights."""
        yrs = self.years_in_scope
        idx = np.searchsorted(yrs, d.year[self.index])
        shape = (len(yrs), self.size*self.columns)
        total, count = np.zeros(shape), np.zeros(shape)
        np.add.at(total, (idx, self.code), v[self.index])
        np.add.at(count, (idx, self.code), 1)
        rng = np.random.default_rng(29173)
        copies = np.zeros((DRAWS, len(yrs)))
        for era in (yrs < 2000, (yrs >= 2000) & (yrs < 2014), yrs >= 2014):
            n = era.sum()
            if n:
                copies[:, era] = rng.multinomial(n, np.full(n, 1./n), DRAWS)
        n = (copies @ count).reshape(DRAWS, self.size, self.columns)
        total = (copies @ total).reshape(n.shape)
        valid = n.min(axis=2) > 0
        w = valid / (1. / np.maximum(1., n)).sum(axis=2)
        gap = (total / np.maximum(1., n)) @ self.sign
        ok = w.sum(axis=1) > 0
        change = (w * gap).sum(axis=1)[ok] / w.sum(axis=1)[ok]
        return {"draws": int(ok.sum()), "median_cells": float(np.median(valid.sum(axis=1))),
                "year_95": ranges(change) if len(change) >= 40 else None}


def centered(x, cell, era):
    """Remove a separate intercept for every cell and era within one depth band."""
    _, index, n = np.unique(3*cell + era, return_inverse=True, return_counts=True)
    sums = np.zeros((len(n), x.shape[1]))
    np.add.at(sums, index, x)
    return x - (sums / n[:, None])[index]


def ridge_map(x, contrast):
    """Linear map from responses to slope times change in mean features.

    Within-group centering of x also removes the corresponding intercepts
    from X' y. Scaling and fitting use only this training set. Identical
    coefficients are used on both sides of each temporal contrast.
    """
    norm = np.linalg.norm(x, axis=0)
    use = norm > 1e-8
    if not use.any():
        return np.zeros((len(contrast), len(x)))
    u = x[:, use] / norm[use]
    g = u.T @ u + .1 * np.eye(use.sum())
    return np.linalg.solve(g, (contrast[:, use] / norm[use]).T).T @ u.T


def influence(d, p, x, train, buffer=False):
    """One prediction per cell, out of area, for the change of the depth gap."""
    diff = p.contrasts(x)
    out = np.zeros((p.size, len(d.year)))
    for side in (0, 1):
        idx = np.flatnonzero(train & (d.side == side))
        area = d.area[idx]
        # Every 1° cell is nested in a 5° area, so centering commutes
        # with removal of entire areas. Separate the three calendar eras.
        xc = centered(x[idx], d.cell[idx], d.era[idx])
        for block in np.unique(p.areas):
            test = np.flatnonzero(p.areas == block)
            if buffer:
                dx = np.abs(area % 72 - block % 72)
                fit = (np.abs(area // 72 - block // 72) > 1) | (np.minimum(dx, 72-dx) > 1)
            else:
                fit = area != block
            if not fit.any():
                raise ValueError("no training areas")
            out[np.ix_(test, idx[fit])] = (2*side-1) * ridge_map(xc[fit], diff[test, side])
    return out


def assess(p, actual, predicted):
    """Spatial uncertainty conditional on the fitted out-of-area models."""
    if len(set(p.areas)) < 2:
        raise ValueError("at least two areas needed for spatial intervals")
    w, draws = p.weight, p.draws
    detail = {}
    for name, values in predicted.items():
        residual = actual - values
        squared = residual**2
        error = np.sqrt(w @ squared)
        control = (actual - predicted["controls"])**2
        diff = np.sqrt(draws @ squared) - np.sqrt(draws @ control)
        detail[name] = {"estimate": w @ values, "residual": w @ residual,
                        "rmse": error, "delta_rmse": error - np.sqrt(w @ control),
                        "delta_rmse_95": ranges(diff), "estimated_95": ranges(draws @ values),
                        "residual_95": ranges(draws @ residual)}
    out = {"observed": w @ actual, "models": detail}
    if "interaction" in predicted:
        base = predicted["controls"]
        r, h = predicted["regime"], predicted["recurrence"]
        both = predicted["both"]
        # Average the two orders of adding the two predictor families.
        effect = {"regime": .5*(r-base+both-h), "recurrence": .5*(h-base+both-r),
                  "interaction": predicted["interaction"]-both, "both": both-base}
        out["increment"] = {k: {"estimate": w @ x, "spatial_95": ranges(draws @ x)}
                            for k, x in effect.items()}
    return out


def shift_check(d, p, control, both):
    """Fixed-state diagnostic. Refit both linear models at every rotation.

    The history summaries stay at observed values. This is a conditional
    check of timing variability, not a generative test of the entire catalog.
    """
    rng = np.random.default_rng(18261)
    _, y = np.unique(d.year, return_inverse=True)
    # Drop rows with no role in either fitting or evaluation.
    op = np.vstack((p.change_matrix, control, both))
    selected = np.any(op != 0., axis=0)
    op = op[:, selected]
    track = d.track[selected]
    year = y[selected]
    contrasts, differences = [], []
    for lo in range(0, DRAWS, 100):
        shift = rng.integers(0, 127, size=(y.max()+1, min(100, DRAWS-lo)))
        result = op @ np.take_along_axis(track, shift[year], axis=1)
        actual, baseline, joint = np.split(result, 3)
        contrasts.extend(p.weight @ actual)
        differences.extend(np.sqrt(p.weight @ ((actual-joint)**2))
                           - np.sqrt(p.weight @ ((actual-baseline)**2)))
    observed = p.weight @ p.change(d.y)
    extreme = np.count_nonzero(np.abs(contrasts) >= abs(observed))
    return {"draws": DRAWS, "gap_change_95": ranges(contrasts),
            "two_sided_tail": (1 + int(extreme)) / (DRAWS + 1),
            "delta_rmse_95": ranges(differences)}


def evaluate(d, p, train, y, *, key="history", buffer=False, full=False):
    actual = p.change(y)
    operators = {name: influence(d, p, x, train, buffer)
                 for name, x in d.features(key).items() if full or name in ("controls", "both")}
    pred = {"zero": np.zeros(p.size)}
    for name, op in operators.items():
        if np.any(op[:, ~np.isfinite(y)]):
            raise ValueError("missing training response")
        pred[name] = op @ np.nan_to_num(y)
    out = assess(p, actual, pred)
    out.update(p.info())
    if full or p.columns == 6:
        out["shifts"] = shift_check(d, p, operators["controls"], operators["both"])
    return out


def match(d, eligible, states):
    """Match state within cell and band across periods. The state distribution
    may differ between depth groups. Hold spatial weights fixed between the
    unbalanced and balanced estimates on exactly the same retained events.
    """
    key = np.column_stack((d.cell, d.side, states))
    _, inv = np.unique(key, axis=0, return_inverse=True)
    n = np.zeros((inv.max()+1, 2))
    np.add.at(n, (inv[eligible], d.period[eligible]), 1.)
    keep = eligible & (n.min(axis=1)[inv] > 0)
    p = Panel(d, keep, d.period)
    if not p.size:
        return {"cells": 0}
    ids = p.index
    counts = n[inv[ids]]
    w = counts[np.arange(len(ids)), 1-d.period[ids]] / counts.sum(axis=1)
    sums = np.bincount(p.code, w * d.y[ids]).reshape(-1, 4)
    totals = np.bincount(p.code, w).reshape(-1, 4)
    balanced = (sums / totals) @ [1., -1., -1., 1.]
    raw = p.change(d.y)
    out = p.info()
    for key, v in (("unbalanced", raw), ("balanced", balanced), ("removed", raw-balanced)):
        out[key] = {"estimate": p.weight @ v,
                    "spatial_95": ranges(p.draws @ v) if out["areas"] > 1 else None}
    return out


def coverage(d, idx):
    def counts(mask):
        def bins(v, names):
            return dict(zip(names, np.bincount(v[mask], minlength=len(names)).tolist()))
        known = (d.classes < 4) & (d.age < 3)
        return {"events": int(mask.sum()), "regime": bins(d.classes, REGIMES),
                "age": bins(d.age, AGES), "ratio": bins(d.phase, PHASES),
                "both": int((known & mask).sum()),
                "regime_and_ratio": int((known & (d.phase < 3) & mask).sum()),
                "large": int(d.clocks["history"][mask, 5].sum())}
    keep = np.zeros_like(d.valid)
    keep[idx] = True
    return {"total": counts(keep),
            "by_group": [counts(keep & (2*d.period+d.side == i)) for i in range(4)]}


def era_diagnostics(d, p):
    """Post-inspection checks of the end-to-end contrast on the six-group map."""
    delta = p.change(d.y)
    def leave(ids):
        values = []
        for block in np.unique(ids):
            use = ids != block
            values.append(np.average(delta[use], weights=p.weight[use]))
        return [min(values), max(values)]

    outcomes = {}
    for key, y in [("catalog", d.y), ("normalized", d.z), ("prior_direction", d.aligned)]:
        outcomes[key] = {**p.describe(y), **p.years(d, y)}
    # Remove one year, recomputing coverage and the weights for each map.
    removed = []
    for yr in p.years_in_scope:
        subset = Panel(d, d.valid & (d.year != yr), d.era, 3, resample=False)
        if subset.size:
            removed.append(subset.weight @ subset.change(d.y))
    coverage = d.valid & d.free
    free = Panel(d, coverage, d.era, 3)
    return {"post_inspection": True, **outcomes, "leave_one_area": leave(p.areas),
            "leave_one_cell": leave(p.cells), "leave_one_year": [min(removed), max(removed)],
            "free_depth": {**free.info(), **free.describe(d.y)} if free.size else {"cells": 0},
            "fit_end_to_end": evaluate(d, p, d.valid, d.y)}


def run(d):
    old = Panel(d, np.ones_like(d.valid), d.period)
    replay = {**old.info(), **old.describe(d.old)}
    prior = json.loads((STUDY / "slab-results.json").read_text())
    recorded = prior["across_periods"]
    if (replay["cells"] != recorded["shared_cells"]
            or replay["events"] != np.ravel(recorded["events"]).tolist()
            or not np.allclose(replay["gaps"]+[replay["change"]], recorded["combined"]["actual"]["estimate"],
                               rtol=0, atol=1e-6)):
        raise ValueError("previous shared-location result did not reproduce")
    for period, name in enumerate(("pooled", "repeat")):
        for side, band in enumerate(("depth_0_40", "depth_70_150")):
            k = (d.period == period) & (d.side == side)
            models = prior[name][band]["models"]
            for v, key in [(d.old, "combined"), (d.y, "inclined")]:
                if k.sum() != models[key]["events"] or abs(v[k].mean()-models[key]["mean_excess"]) > 1e-6:
                    raise ValueError("band replay failed")
    p = Panel(d, d.valid, d.period)
    main = p.describe(d.y)
    if not np.allclose(p.change_matrix @ d.y, p.change(d.y), atol=1e-7):
        raise ValueError("timing operator differs from the grouped estimate")
    main.update(p.years(d, d.y))
    result = {
        "design": {"plan_sha256": PLAN, "unit": "Pa", "history_years": 10,
                   "eligible": [[1986, 1999], [2000, 2013], [2014, 2025]],
                   "periods": ["1986–99 plus 2014–25", "2000–13"],
                   "order": ["pooled_shallow", "pooled_deep", "middle_shallow", "middle_deep"],
                   "original_targets": len(d.year), "exact_10_km": int(np.sum(d.valid & (d.depth == 10.))), "draws": DRAWS, "ridge": .1},
        "replay": replay,
        "coverage": coverage(d, np.flatnonzero(d.valid)),
        "panel": {**p.info(), "coverage": coverage(d, p.index),
                  "previous": p.describe(d.old), "catalog": main,
                  "prior_direction": p.describe(d.aligned), "normalized": p.describe(d.z)},
        "fit": evaluate(d, p, d.valid, d.y, full=True),
    }
    known, matchable, measured = d.classes < 4, d.age < 3, d.phase < 3
    result["state_balance"] = {
        "regime": match(d, d.valid & known, d.classes),
        "any_match": match(d, d.valid, matchable),
        "age": match(d, d.valid & matchable, d.age),
        "ratio": match(d, d.valid & measured, d.phase),
        "joint": match(d, d.valid & known & matchable, 4*d.classes + d.age),
    }
    chronology = Panel(d, d.valid, d.era, 3)
    result["three_eras"] = {**chronology.info(), **chronology.describe(d.y)}
    result["era_diagnostics"] = era_diagnostics(d, chronology)
    late = Panel(d, d.era > 0, (d.era == 2).astype(int))
    early = (d.era == 0) & d.valid
    result["chronological"] = {**late.describe(d.y), **evaluate(d, late, early, d.y)}
    near = d.valid & np.isfinite(d.clocks["recent"][:, 0])
    sensitivity = {}
    for name, mask, target in [("prior_direction", d.valid, d.aligned),
                               ("normalized", d.valid, d.z),
                               ("buffer", d.valid, d.y),
                               ("without_10", d.valid & (d.depth != 10.), d.y),
                               ("free_depth", d.valid & d.free, d.y),
                               ("seven_days", near, d.y)]:
        panel = Panel(d, mask, d.period)
        sensitivity[name] = evaluate(d, panel, mask, target, buffer=name == "buffer",
                                     key="recent" if name == "seven_days" else "history")
    # Can a difference arise simply from where the two records exist?
    h = d.clocks["history"]
    x = np.column_stack([d.base, d.classes < 4, h[:, [0, 3, 5]]])
    availability = influence(d, p, x, d.valid) @ d.y
    controls = influence(d, p, d.base, d.valid) @ d.y
    combined = influence(d, p, d.features()["both"], d.valid) @ d.y
    comparison = assess(p, p.change(d.y), {"controls": availability, "basic": controls, "both": combined})
    comparison["models"]["availability"] = comparison["models"].pop("controls")
    result["availability_check"] = {"post_inspection": True, "baseline": "availability", **comparison}
    result["sensitivity"] = sensitivity
    return result


if __name__ == "__main__":
    data = Data(read(ROOT / ".cache" / "loading" / "cycle.jsonl"))
    print(json.dumps(run(data), allow_nan=False, sort_keys=True, indent=2))
