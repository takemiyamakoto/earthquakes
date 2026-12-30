"""Supplementary calibration after the planned 499-catalog size check."""
import numpy as np

from panel import OUTPUT, dump, load
from selection import calibrate, phase_data, power, scan, shifted, synthetic, tail, wilson


def check(train, ref, obs, trials):
    standard, _, _ = calibrate(train)
    def maxima(y):
        return np.nanmax(abs(standard(y)), axis=-1)
    z = maxima(ref)
    cutoff = np.sort(z)
    results = {}
    for key, trial in trials.items():
        values = maxima(trial)
        p = (len(z)+1-np.searchsorted(cutoff, values-1.e-10))/(1+len(z))
        n = (p <= .05).sum()
        results[key] = {"draws": len(values), "reject": n,
                        "fraction": n/len(values), "wilson95": wilson(n, len(values))}
    return {"tail": tail(maxima(obs), z), "reference": len(z), "power": results}


def run(x):
    phase = phase_data(x)
    _, actual = scan(x, phase, np.zeros((1, len(x.time)), dtype=int), True)
    def simulate(rng, n, b=0.):
        return scan(x, phase, synthetic(x, phase, rng, n, b), False)[1]
    def calendar(seed):
        return scan(x, phase, shifted(x, np.random.default_rng(seed), 1999), True)[1]
    rng = np.random.default_rng(420732)
    train = simulate(rng, 999)
    trials = {str(b): simulate(rng, 499, b) for b in (0, .5, 1, 2)}
    trials["new_null"] = simulate(np.random.default_rng(420735), 1999)
    original = power(trials["0"], train)
    if original["rejections"] != 39:
        raise ValueError("original calibration changed")
    ref = simulate(np.random.default_rng(420734), 1999)
    return {"synthetic": check(train, ref, actual[0], trials),
            "calendar": check(calendar(420731), calendar(420736), actual[0], {})}


if __name__ == "__main__":
    report = run(load())
    dump(OUTPUT / "results/recalibration.json", report)
    print(report)
