"""Can the timing pattern in other regions account for M2 in one left out?

Use a bounded first-harmonic moment estimate for conditional timing.
The fitting step never uses the focal receiver's observed timing phase.
"""
import numpy as np

if __package__:
    from . import loading_state as state
else:
    import loading_state as state


COMPARISONS = (("direction", "rotating_equal_strength", "shared_equal_strength"),
               ("extra_direction", "both", "strength_only"), ("joint", "both", "constant"),
               ("offset_beyond_sign", "both", "peak_trough"), ("sign", "peak_trough", "uniform"))


def direction(x):
    return np.divide(x, abs(x), out=np.zeros_like(x), where=abs(x) > 1.e-12)


def coefficients(m):
    """Input axes are training fold, era, depth, replicate."""
    shared = m.mean(axis=1, keepdims=True)
    axis = direction(shared)
    radius = abs(m).mean(axis=1, keepdims=True)
    # With log intensity Re[conj(b) u], b ≈ 2 E[u] for weak modulation.
    # Use one moment step for every fold. Never optimize an angle on test.
    return {"constant": 2*np.broadcast_to(shared, m.shape),
            "strength_only": 2*axis*np.maximum(0., (m*axis.conj()).real),
            "shared_equal_strength": 2*np.broadcast_to(radius*axis, m.shape),
            "rotating_equal_strength": 2*radius*direction(m),
            "peak_trough": 2*m.real.astype(complex),
            "both": 2*m}


def training(p, blocks):
    """Drop incomplete cells from training. Score every held-out event."""
    labels, inverse = np.unique(blocks, return_inverse=True)
    train = np.zeros((len(labels), 6, len(blocks)))
    size = []
    for f in range(len(labels)):
        keep = inverse != f
        n = np.bincount(p.code[keep], minlength=6*p.size).reshape(p.size, 6)
        good = n.min(axis=1) > 0
        if not good.any():
            raise ValueError("empty training set")
        size.append(int(good.sum()))
        w = p.weight*good
        w = w/w.sum()
        j = np.flatnonzero(keep)
        train[f, p.group[j], j] = w[p.cell_index[j]]/n.ravel()[p.code[j]]
    if not np.allclose(train.sum(axis=2), 1.):
        raise ValueError("bad training weights")
    return train, inverse, labels, size


def fits(p, design, selected):
    train, inverse, _, _ = design
    m = (train @ selected).reshape(len(train), 3, 2, -1)
    for name, beta in coefficients(m).items():
        yield name, beta[inverse, p.group//2, p.group % 2]


def evaluate(unit, beta, selected, stress=None):
    """Log probability relative to uniform. Rows are events and columns draws."""
    # |beta| <= 4 makes direct exponentiation well-conditioned.
    out = np.empty_like(beta.real)
    forecast = None
    for first in range(0, beta.shape[1], 64):
        s = slice(first, first+64)
        b = beta[:, s, None]
        log_rates = b.real*unit[:, None, :].real + b.imag*unit[:, None, :].imag
        weights = np.exp(log_rates)
        score = (beta[:, s].conj()*selected[:, s]).real
        out[:, s] = score-np.log(weights.mean(axis=2))
        if stress is not None:
            if beta.shape[1] != 1:
                raise ValueError("expected stress requires a single fit")
            forecast = (weights[:, 0]*stress).sum(axis=1)/weights[:, 0].sum(axis=1)
    return out, forecast


def switches(actual, g):
    recorded = (actual[:, 0] > 1e-9) & (actual[:, 2] < -1e-9)
    modeled = (g[:, 0] > 1e-9) & (g[:, 2] < -1e-9)
    return {"actual": int(recorded.sum()), "modeled": int(modeled.sum()),
            "matched": int((recorded & modeled).sum()), "missed": int((recorded & ~modeled).sum()),
            "extra": int((~recorded & modeled).sum())}


def compare(p, unit, stress, block, all_four):
    design = training(p, block)
    actual = state.gap_by_cell(p, stress[:, 0])
    observed = state.change(actual)
    raw = unit[:, :1]
    centered = raw-unit.mean(axis=1, keepdims=True)
    prediction = {"uniform": np.zeros_like(actual)}
    scores = {"uniform": np.zeros(len(raw))}
    total = state.gap_by_cell(p, all_four[:, 0])
    joint = {"uniform": np.zeros_like(actual)}
    for name, beta in fits(p, design, centered):
        log, mean = evaluate(unit, beta, raw, stress)
        _, four = evaluate(unit, beta, raw, all_four)
        joint[name] = state.gap_by_cell(p, four)
        scores[name] = log[:, 0]
        prediction[name] = state.gap_by_cell(p, mean)
    results = {}
    for k, g in prediction.items():
        results[k] = {**state.weighted(p, g),
                      "vs_uniform": state.error(p, observed, state.change(g), np.zeros(p.size)),
                      "timing_vs_uniform": state.timing_log(p, scores[k]),
                      "switches": switches(actual, g),
                      "all_four": {**state.weighted(p, joint[k]),
                                   "switches": switches(total, joint[k]),
                                   "vs_uniform": state.error(p, state.change(total),
                                                             state.change(joint[k]), np.zeros(p.size))}}
    differences = {}
    for tag, a, b in COMPARISONS:
        diff = scores[a]-scores[b]
        balanced = state.group_means(p, diff)
        areas = []
        for group in np.unique(p.clusters):
            ids = p.clusters == group
            areas.append(np.average(balanced[ids].mean(axis=1), weights=p.weight[ids]))
        by_group = (p.weight @ balanced).reshape(3, 2)
        differences[tag] = {**state.timing_log(p, diff),
                            "vs_reference": state.error(p, observed, state.change(prediction[a]),
                                                        state.change(prediction[b])),
                            "regional_nats": areas,
                            "by_era_band_nats": by_group.tolist(),
                            "regions_improved": int((np.array(areas) > 0.).sum())}
    return {"folds": len(design[2]), "minimum_training_cells": min(design[3]),
            "models": results, "comparisons": differences}, prediction


def refit_shifts(p, unit, design, shifts, report):
    """Refit both directions for every common-by-year shift, including training."""
    index = shifts[:, :state.cycle.DRAWS]
    selected = np.take_along_axis(unit, index, axis=1)
    centered = selected-unit.mean(axis=1, keepdims=True)
    weight = p.weight[p.cell_index]/(6*p.counts.ravel()[p.code])
    values = {"uniform": np.zeros(index.shape[1])}
    for name, beta in fits(p, design, centered):
        scores, _ = evaluate(unit, beta, selected)
        values[name] = weight @ scores
    for tag, a, b in COMPARISONS:
        v = values[a]-values[b]
        info = report["comparisons"][tag]
        info["refit_shifts"] = {"draws": len(v), "central_95": state.cycle.ranges(v),
                                "upper_tail": (1+int((v >= info["balanced_nats"]).sum()))/(len(v)+1)}
