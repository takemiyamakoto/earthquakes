"""Exact additive score accounting for frozen matched ridge."""

import sys
from pathlib import Path
from concurrent.futures import ProcessPoolExecutor
from itertools import product
import numpy as np

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
sys.path.insert(0, str(ROOT / "research/reliability-next"))
import archive as ar  # noqa: E402
import model  # noqa: E402

YEARS = tuple(range(2014, 2027, 2))
GROUPS = {
    "dynamic": {
        "forecast": [0, 1, 20, 21, 22, 23],
        "direct": [2, 3, 4, 5],
        "engineered": list(range(6, 16)),
        "spatial": [16, 17, 18, 19, 27],
        "reports": [24, 25, 26],
    },
    "fixed": {
        "steady": [0, 1],
        "activity": [2, 3, 4, 5, 6, 9, 12, 13],
        "mixture": [7, 8, 10, 11],
        "errors": [14, 15],
    },
}
STUDY = "2255bc429c73c73d5266004eff0cb7a3cd34274d47c7fa37604402cfe08a4a09"


def prepare():
    assert ar.digest(HERE / "PLAN.md") == (HERE / "PLAN.sha256").read_text().split()[0]
    assert ar.digest(ar.DECISION) == STUDY
    for name, p in (("dynamic", 28), ("fixed", 16)):
        assert sorted(sum(GROUPS[name].values(), [])) == list(range(p))


def info(h, y, part):
    assert y in YEARS and h in ar.HORIZONS
    m = ar.read(ar.OUT / f"models/{h}-{y}-{part}.json")
    assert (
        m["year"] == y
        and m["lastBlock"] == y - 2
        and m["horizon"] == h
        and m["part"] == part
    )
    return m


def log_rate(x):
    return np.clip(x, -0.8, 0.8) * 0.8


def path_gradient(x, mu, n):
    d = log_rate(x)
    return np.divide(n * d - mu * np.expm1(d), x, out=0.8 * (n - mu), where=x != 0)


def account(part, m, X, mu, n):
    beta = np.asarray(m["beta"])
    terms = np.zeros(len(beta))
    for idx in model.chunks(len(n)):
        z = model.design(model.standardized(X[idx], m))
        terms += path_gradient(z @ beta, mu[idx], n[idx]) @ z
    terms *= beta
    groups = {"intercept": float(terms[0])}
    groups.update(
        {k: float(terms[np.array(cols) + 1].sum()) for k, cols in GROUPS[part].items()}
    )
    return dict(
        gain=float(terms.sum()),
        groups=groups,
        terms=terms.tolist(),
        events=int(n.sum()),
        expected=float(mu.sum()),
    )


def one(key):
    h, y = key
    with np.load(ar.C / f"scores-{h}-{y}.npz") as file:
        raw = file["raw"]
        gains = file["gains"]
    outcome = ar.read(ar.OUT / f"gains/{h}-{y}.json")
    result = dict(h=h, year=y, n=sum(d["n"] for d in ar.ledger(h, y)))
    for s, scenario in enumerate(ar.SCENARIOS):
        record = {}
        for part in GROUPS:
            r = account(part, info(h, y, part), *model.samples(h, y, part, s))
            assert abs(r["gain"] - outcome[scenario][part]["ridge"]) < 1e-7
            record[part] = r
        assert sum(record[k]["events"] for k in GROUPS) == result["n"]
        n, soon, expected, first, repeat = raw[s][:, [0, 1, 4, 5, 6]].T
        assert int(n.sum()) == result["n"]
        assert np.max(abs(first + repeat + soon - expected - gains[s, :, 0])) < 1e-7
        totals = n @ np.log(expected / soon) + (soon - expected).sum()
        final = sum(record[k]["gain"] for k in GROUPS)
        assert abs(final - gains[s, :, 0].sum()) < 1e-7
        record.update(
            ridge=final,
            mixed=float(gains[s, :, 2].sum()),
            totals=float(totals),
            placement=float(final - totals),
            first=float(first.sum()),
            repeat=float(repeat.sum()),
            penalty=float((soon - expected).sum()),
            expected=float(expected.sum()),
        )
        result[scenario] = record
    return result


def resample(values, n):
    n = np.asarray(n)
    values = np.asarray(values)
    pooled = float(values.sum() / n.sum())
    a = dict(gain=pooled, wins=int((values > 0).sum()))
    if len(n) == 6:
        draws = np.asarray(list(product(range(6), repeat=6)))
        a.update(
            interval=np.quantile(
                values[draws].sum(1) / n[draws].sum(1), [0.025, 0.975]
            ).tolist()
        )
    return a


def aggregate(blocks, h, scenario):
    n = [row["n"] for row in blocks]
    data = [row[scenario] for row in blocks]
    summary = {"n": sum(n), "windows": len(n)}
    for k in ("ridge", "mixed", "totals", "placement", "first", "repeat", "penalty"):
        summary[k] = resample([row[k] for row in data], n)
    summary["expected"] = sum(row["expected"] for row in data)
    summary["observed"] = sum(n)
    for part, groups in GROUPS.items():
        sub = [r[part] for r in data]
        p = summary[part] = resample([r["gain"] for r in sub], n)
        p["expected"] = sum(r["expected"] for r in sub)
        p["observed"] = sum(r["events"] for r in sub)
        p["terms"] = (np.array([r["terms"] for r in sub]).sum(0) / sum(n)).tolist()
        p["groups"] = {
            k: resample([r["groups"][k] for r in sub], n)
            for k in ("intercept", *groups)
        }
    phase = "replay" if len(n) > 1 else "extension"
    baseline = ar.read(ar.OUT / f"{phase}.json")[scenario][str(h)]
    for k, archived in (("ridge", "ridge"), ("mixed", "selected")):
        assert abs(summary[k]["gain"] - baseline["methods"][archived]["gain"]) < 1e-10
    assert abs(summary["expected"] - baseline["methods"]["ridge"]["expected"]) < 1e-6
    return summary


def run():
    prepare()
    with ProcessPoolExecutor(2) as pool:
        blocks = list(pool.map(one, product(ar.HORIZONS, YEARS)))
    result = {
        "units": "Block values in total nats. Summary terms, gains and ranges in nats per event.",
        "groups": GROUPS,
        "blocks": blocks,
    }
    for phase, years in (("replay", YEARS[:-1]), ("extension", YEARS[-1:])):
        result[phase] = {}
        for h in ar.HORIZONS:
            select = [row for row in blocks if row["h"] == h and row["year"] in years]
            result[phase][str(h)] = {s: aggregate(select, h, s) for s in ar.SCENARIOS}
    ar.save(HERE / "attribution.json", result)
    print("Verified", len(blocks), "blocks in both conditions")


if __name__ == "__main__":
    run()
