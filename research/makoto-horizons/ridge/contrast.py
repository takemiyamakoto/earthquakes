"""Diagnostic for archived dynamic input 21, conditional on the old fit."""

from concurrent.futures import ProcessPoolExecutor
from itertools import product
import numpy as np
from attribution import HERE, YEARS, ar, model, info, log_rate, path_gradient, prepare

BINS = ("belowHalf", "withinFactorTwo", "aboveDouble")


def split(x):
    assert ar.MID[21] == 0 and ar.SCALE[21] == 1
    return np.select([x < -np.log(2.0), x > np.log(2.0)], [0, 2], default=1)


def block(key):
    h, y = key
    m = info(h, y, "dynamic")
    beta = np.asarray(m["beta"])
    result = dict(slope=0.8 * beta[22] / (m["sd"][21] * ar.SCALE[21]), h=h, year=y)
    for s, scenario in enumerate(ar.SCENARIOS):
        x, mu, n = model.samples(h, y, "dynamic", s)
        totals = np.zeros((3, 5))
        for ix in model.chunks(len(x)):
            groups = split(x[ix, 21])
            z = model.design(model.standardized(x[ix], m))
            b = z @ beta
            path = path_gradient(b, mu[ix], n[ix]) * z[:, 22] * beta[22]
            for i, w in enumerate(
                (None, n[ix], mu[ix], mu[ix] * np.exp(log_rate(b)), path)
            ):
                totals[:, i] += np.bincount(groups, weights=w, minlength=3)
        result[scenario] = totals.tolist()
    return result


def run():
    prepare()
    assert (
        ar.digest(HERE / "CONTRAST.md")
        == (HERE / "CONTRAST.sha256").read_text().split()[0]
    )
    attr = ar.read(HERE / "attribution.json")
    with ProcessPoolExecutor(2) as pool:
        data = list(pool.map(block, product(ar.HORIZONS, YEARS)))
    out = dict(
        blocks=data,
        columns=["cellIssues", "events", "Soon", "ridge", "input21TotalNats"],
        bins=BINS,
    )
    for phase, years in (("replay", YEARS[:-1]), ("extension", YEARS[-1:])):
        out[phase] = {}
        for h in ar.HORIZONS:
            rows = [b for b in data if b["year"] in years and b["h"] == h]
            a = out[phase][str(h)] = {"slopes": [float(t["slope"]) for t in rows]}
            for scenario in ar.SCENARIOS:
                ref = attr[phase][str(h)][scenario]
                sub = ref["dynamic"]
                agg = np.sum([b[scenario] for b in rows], axis=0)
                _, events, expected, _, contribution = agg.sum(axis=0)
                assert int(events) == sub["observed"]
                assert abs(expected - sub["expected"]) < 1e-6
                assert abs(contribution - ref["n"] * sub["terms"][22]) < 1e-7
                a[scenario] = {
                    k: dict(
                        cellIssues=int(n),
                        events=int(y),
                        soon=float(s),
                        ridge=float(r),
                        gain=float(g / ref["n"]),
                    )
                    for k, (n, y, s, r, g) in zip(BINS, agg, strict=True)
                }
    ar.save(HERE / "contrast.json", out)
    print("Contrast totals reconciled")


if __name__ == "__main__":
    run()
