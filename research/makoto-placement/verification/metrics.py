"""Score complete global fields from their means, with no off-support shortcuts."""

from math import fsum
from bisect import bisect_right
import numpy as np
import geometry_check as g

BUDGETS = (130, 1304, 6520)
CUTS = (1e-6, 1e-5, 1e-4, 1e-3, 1e-2, 0.05, 0.10, 0.25, 0.50)


def region_ids():
    widths = g.width(18)
    ends = np.cumsum(widths).tolist()
    labels = []
    for w in g.W:
        # Compute the band from the exact rational equal-area coordinate.
        row = ((2 * len(labels) + w) * ends[-1]) // (2 * g.N)
        j = bisect_right(ends, row)
        origin = ends[j] - widths[j]
        for k in range(w):
            # Match the archive's choice of side at coarse meridians.
            lng = 360.0 * (k + 0.5) / w - 180
            col = int((lng + 180.0) * widths[j] / 360.0)
            labels.append(origin + min(col, widths[j] - 1))
    return np.asarray(labels, dtype=int)


def probability_metrics(m, hazard, observed):
    hit = observed > 0
    proposal = -np.expm1(-hazard * m)
    p = np.minimum(proposal, m)
    g.require(np.isfinite(p).all() and 0 < p.min() <= p.max() <= 1, "Probability")
    log_survival = -hazard * m
    bounded = proposal > m
    log_survival[bounded] = np.log1p(-m[bounded])
    brier = np.sum((p - hit) ** 2)
    log_score = np.where(hit, np.log(p), log_survival).sum()
    bands = []
    prev = 0.0
    for cap in (*CUTS, 2):
        keep = (p >= prev) & (p < cap)
        bands.append((keep.sum(), p[keep].sum(), hit[keep].sum()))
        prev = cap
    return brier, log_score, np.array(bands)


def gains(m, base, n):
    # The count factorial cancels for the same labels.
    first = n > 0
    repeat = n - first
    a = np.log(m)
    b = np.log(base)
    raw = (n * a - m) - (n * b - base)
    value = np.sum(n * a - m) - np.sum(n * b - base)
    change = [
        m.sum() - base.sum(),
        value,
        a[first].sum() - b[first].sum(),
        (a @ repeat) - (b @ repeat),
    ]
    return change, raw


def captures(m, n, budgets=BUDGETS):
    order = np.argsort(-m, kind="stable")
    result = []
    for k in budgets:
        observed = n[order[:k]]
        result.extend((int(observed.sum()), np.count_nonzero(observed)))
    return order, result


def verify_grid(
    cells, predicted, target, base, hazard, n, region, daily, opening, scorer
):
    off = np.ones(len(base), bool)
    off[cells] = False
    values = np.repeat(base[:, None], predicted.shape[1] + 1, axis=1)
    values[cells, 1:] = predicted
    g.require(np.isfinite(values).all() and values.min() > 0, "rates")
    g.require((values[off] == base[off, None]).all(), "changed beyond support")
    g.require(np.isfinite(hazard).all() and hazard.min() > 0, "companion")
    high = dict(world=0.0, count=0.0, regions=0.0, binary=0.0, bands=0.0)
    # Also compare ranked sets chosen using the scorer's abbreviated sort.
    ids = np.arange(len(base))
    left = ids[off]
    candidates = np.r_[scorer.best(base[off], left, BUDGETS[-1]), cells]
    scored = base.copy()
    for j, m in enumerate(values.T):
        row = daily[j]
        totals, raw = gains(m, base, n)
        parts = np.zeros_like(opening[:, j])
        np.add.at(parts, region, raw)
        high["world"] = max(
            high["world"], g.error(totals[0], 0, 1e-9), g.error(totals[0], row[0], 1e-9)
        )
        high["count"] = max(
            high["count"],
            g.error(totals[1:], row[1:4], 1e-6),
            g.error(totals[1], fsum(raw), 1e-6),
        )
        high["regions"] = max(high["regions"], g.error(parts, opening[:, j], 1e-6))
        brier, probability, bands = probability_metrics(m, hazard, n)
        high["binary"] = max(
            high["binary"], g.error([brier, probability], row[4:6], 1e-6)
        )
        stored = row[12:].reshape(10, 3)
        np.testing.assert_array_equal(bands[:, [0, 2]], stored[:, [0, 2]])
        high["bands"] = max(high["bands"], g.error(bands[:, 1], stored[:, 1], 1e-6))
        order, observed = captures(m, n)
        np.testing.assert_array_equal(observed, row[6:12])
        if j:
            scored[cells] = target[:, j - 1]
        picks = candidates
        for k in reversed(BUDGETS):
            picks = scorer.best(scored[picks], picks, k)
            np.testing.assert_array_equal(np.sort(order[:k]), np.sort(picks))
    return high
