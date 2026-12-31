"""Were reports soon after a large earthquake listed at a different pace? Promised in AMENDMENT-3.md."""

import json

import numpy as np

import arrivals as ar
from arrivals import HERE

LARGE, DAYS, KM = 6.5, 30, 300
CLASSES = ((4.0, 4.5), (4.5, 4.8), (4.8, 5.0), (5.0, 9.9))


def unit(x):
    lat, lon = np.radians(x[:, 1]), np.radians(x[:, 2])
    return np.stack((np.cos(lat) * np.cos(lon), np.cos(lat) * np.sin(lon), np.sin(lat)), 1)


def told(w):
    return dict(reports=len(w), median_hours=float(np.median(w) * 24), over_a_day=float((w > 1).mean())) if len(w) else dict(reports=0)


def main():
    ids, x = ar.table()
    known = ar.histories()
    have = np.array([k in known for k in ids])
    wait = np.array([ar.delay(known[k]) if k in known else np.nan for k in ids])
    big = np.flatnonzero(x[:, 4] >= LARGE - 1e-9)
    u = unit(x)
    near = np.zeros(len(x), bool)
    for j in big:
        age = x[:, 0] - x[j, 0]
        near |= (age > 0) & (age <= DAYS) & (u @ u[j] > np.cos(KM / 6371))
    out = dict(large=len(big), days=DAYS, km=KM, classes={})
    for lo, hi in CLASSES:
        of = have & (x[:, 4] >= lo - 1e-9) & (x[:, 4] < hi - 1e-9)
        a, b = wait[of & near], wait[of & ~near]
        rng = np.random.default_rng(ar.SEED)
        both, n = np.concatenate((a, b)) > 1, len(a)
        gap = lambda v: v[:n].mean() - v[n:].mean()
        chance = [abs(gap(rng.permutation(both))) >= abs(gap(both)) - 1e-12 for _ in range(4000)] if n else [1]
        out["classes"][f"M{lo}-{hi}"] = dict(near=told(a), elsewhere=told(b), chance=float(np.mean(chance)))
    (HERE / "results/pace.json").write_text(json.dumps(out, indent=1) + "\n")
    print(json.dumps(out, indent=1))


if __name__ == "__main__":
    main()
