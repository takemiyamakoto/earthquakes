"""Exact alignment and exposure-cost decomposition of frozen increments."""

from concurrent.futures import ProcessPoolExecutor
from itertools import product
import numpy as np

from attribution import YEARS, HERE, ar, model, prepare, info, resample


def terms(mu, n, base, alternative):
    fitted = mu * np.exp(base)
    delta = alternative - base
    alignment = (n - fitted) @ delta
    cost = fitted @ (np.expm1(delta) - delta)
    assert cost > -1e-11
    return float(alignment), float(cost)


def run_block(key):
    h, y = key
    expected = ar.read(ar.OUT / f"gains/{h}-{y}.json")
    data = dict(h=h, year=y, n=sum(d["n"] for d in ar.ledger(h, y)))
    for s, scenario in enumerate(ar.SCENARIOS):
        out = data[scenario] = {}
        for part in ("fixed", "dynamic"):
            rows = out[part] = {}
            m = info(h, y, part)
            x, mu, n = model.samples(h, y, part, s)
            rates = model.predict(m, x)
            for name in ("mixed", "cart"):
                alignment, cost = terms(mu, n, rates["ridge"], rates[name])
                gain = alignment - cost
                saved = expected[scenario][part]
                assert abs(gain - (saved[name] - saved["ridge"])) < 1e-7
                rows[name] = dict(gain=gain, alignment=alignment, cost=cost)
    return data


def run():
    prepare()
    assert (
        ar.digest(HERE / "INCREMENTS.md")
        == (HERE / "INCREMENTS.sha256").read_text().split()[0]
    )
    with ProcessPoolExecutor(2) as pool:
        blocks = list(pool.map(run_block, product(ar.HORIZONS, YEARS)))
    record = dict(blocks=blocks)
    for phase, years in (("replay", YEARS[:-1]), ("extension", YEARS[-1:])):
        record[phase] = {}
        ref = ar.read(ar.OUT / f"{phase}.json")
        for h in ar.HORIZONS:
            source = [row for row in blocks if row["h"] == h and row["year"] in years]
            n = [v["n"] for v in source]
            score = record[phase][str(h)] = {}
            for scenario in ar.SCENARIOS:
                score[scenario] = {}
                for model_name in ("mixed", "cart"):
                    out = score[scenario][model_name] = {}
                    for population in ("dynamic", "fixed", "all"):
                        rows = out[population] = {}
                        parts = (
                            ("dynamic", "fixed")
                            if population == "all"
                            else (population,)
                        )
                        for metric in ("gain", "alignment", "cost"):
                            v = [
                                sum(r[scenario][p][model_name][metric] for p in parts)
                                for r in source
                            ]
                            rows[metric] = resample(v, n)
                    full = ref[scenario][str(h)]["methods"]
                    target = (
                        full["selected" if model_name == "mixed" else "cart"]["gain"]
                        - full["ridge"]["gain"]
                    )
                    assert abs(out["all"]["gain"]["gain"] - target) < 1e-10
    ar.save(HERE / "increments.json", record)
    print("Reconciled nonlinear score changes")


if __name__ == "__main__":
    run()
