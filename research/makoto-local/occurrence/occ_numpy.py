"""Full NumPy re-evaluation of the first issue of each forecast block."""

import numpy as np
from scipy.special import expit

from layers import SHAPE, SIZE, obs

EDGES = [1e-6, 1e-5, 1e-4, 0.001, 0.01, 0.05, 0.1, 0.25, 0.5]


def reference(
    h, soon, offset, r, anchor, rel, report, profile, n, params, effect, mark, move
):
    q = params[0]
    m = soon * offset
    p = obs.c.p0(h, m, params)
    a = p * ((1 - p) * r[:, 2] + p)
    void = -q * m if h == 30 else -np.log1p(params[2] * params[1] * m) / params[2]
    oldlog = void + np.log((1 - p) + (2 - r[:, 2]) * p)
    oldmean = a + (m - p) * r[:, 5]
    v = anchor * np.exp(0.5 * np.where(rel > 3, effect[:, 5], effect[:, 2]))
    b = -np.expm1(-v) * mark[obs.mark_code(v, rel, report, profile)]
    base = 0.35 * a + 0.65 * b if h == 1 else a
    lv = np.floor(np.log2(a) + 0.5).astype(int).clip(-23, 0) + 23
    contrast = np.floor(np.log2(rel) + 0.5).astype(int).clip(-3, 8) + 3
    disagreement = np.where(b * 1.08 < a, 0, np.where(b > 1.08 * a, 2, 1))
    idx = np.ravel_multi_index((lv, contrast, report, profile, disagreement), SHAPE)
    z = (n > 0).astype(float)
    w = base * (1 - base)
    stats = np.column_stack(
        [
            np.bincount(idx, weights=(1 + 5 * w) * g, minlength=SIZE)
            for g in (z - base, w)
        ]
    )
    logit = np.log(base) - (np.log1p(-base) if h == 1 else oldlog)
    adj = logit[:, None] + np.log1p(move[idx])
    pred = expit(adj).T
    output = []
    for j, pr in enumerate((-np.expm1(-q * soon), a, b, base, *pred)):
        top = np.argsort(-pr, kind="stable")[:6520]
        if j == 0:
            none = -q * soon
        elif j == 1 or (j == 3 and h != 1):
            none = oldlog
        elif j >= 4:
            none = -np.logaddexp(0.0, adj[:, j - 4])
        else:
            none = np.log1p(-pr)
        bins = np.searchsorted(EDGES, pr, side="right")
        bands = np.stack(
            [np.bincount(bins, weights=t, minlength=10) for t in (None, pr, z)], axis=1
        ).ravel()
        high = []
        for t in (0.1, 0.5, 0.8):
            mask = pr >= t
            high.extend([mask.sum(), pr[mask].sum(), z[mask].sum()])
        output.append(
            np.r_[
                np.sum((pr - z) ** 2),
                np.sum(np.where(z, np.log(pr), none)),
                np.sum(pr > oldmean),
                z[top].sum(),
                n[top].sum(),
                bands,
                high,
                pr[a >= 0.5].sum(),
            ]
        )
    return np.array(output), stats
