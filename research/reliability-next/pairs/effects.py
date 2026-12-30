"""Post hoc additive contribution and single-pair removal, at fixed coefficients."""

from concurrent.futures import ProcessPoolExecutor
from pathlib import Path
import os
import sys

os.environ["OMP_NUM_THREADS"] = "1"
os.environ["OPENBLAS_NUM_THREADS"] = "1"
os.environ["VECLIB_MAXIMUM_THREADS"] = "1"
os.environ["MKL_NUM_THREADS"] = "1"
sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

import numpy as np
import archive as a
import model

HERE = Path(__file__).resolve().parent
FAMILY = {"deep": 0.4, "relu": 0.3, "geometry": 0.3}
YEARS = tuple(range(2014, 2027, 2))


def require(value, reason):
    if not value:
        raise ValueError(reason)


def total_gain(eta, mu, n):
    return float(n @ eta - mu @ np.expm1(eta))


def shift(b, r):
    return 0.8 * np.clip(b + 0.55 * np.clip(r, -0.55, 0.55), -0.8, 0.8)


def gradient(b, r, mu, n):
    # Average score derivative wrt the unscaled response along the path
    # from zero to r. Clip the increment directly to avoid cancellation.
    change = 0.8 * np.clip(0.55 * np.clip(r, -0.55, 0.55), -0.8 - b, 0.8 - b)
    fitted = mu * np.exp(0.8 * b)
    gain = n * change - fitted * np.expm1(change)
    zero = np.where(np.abs(b) < 0.8, 0.44 * (n - fitted), 0.0)
    return np.divide(gain, r, out=zero, where=r != 0.0)


def lookup(params):
    z = np.arange(257**2)
    x, y = (z // 257 - 128) / 32, (z % 257 - 128) / 32
    return np.array(
        [
            [w * model.response(pair["rules"][k], x, y) for k, w in FAMILY.items()]
            for pair in params["pairs"]
        ]
    )


def run_block(year):
    require(year in YEARS, "Unapproved period")
    source = a.read(a.OUT / f"gains/1-{year}.json")
    events = sum(d["n"] for d in a.ledger(1, year))
    block = {"year": year, "events": events}
    for part, axes in model.PAIRS.items():
        path = a.OUT / f"models/1-{year}-{part}.json"
        params = a.read(path)
        require([tuple(p["axes"]) for p in params["pairs"]] == axes, "Wrong axes")
        require(
            params["lastBlock"] == year - 2
            and params["year"] == year
            and params["horizon"] == 1,
            "Incorrect forecast",
        )
        tab = lookup(params)
        for s, key in enumerate(a.SCENARIOS):
            data = block.setdefault(key, {})
            X, mu, n = model.samples(1, year, part, s)
            ridge = full = 0.0
            components = np.zeros((len(axes), len(FAMILY)))
            omission = np.zeros(len(axes))
            for sl in model.chunks(len(X)):
                z = model.standardized(X[sl], params)
                b = (model.design(z) @ params["beta"]).clip(-0.8, 0.8)
                terms = np.empty((len(axes), len(FAMILY), len(b)))
                for j, (k, other) in enumerate(axes):
                    idx = (z[:, k].astype(np.int32) + 128) * 257 + (z[:, other] + 128)
                    terms[j] = tab[j][:, idx]
                p = terms.sum(axis=1)
                r = p.sum(axis=0)
                anchor = total_gain(0.8 * b, mu[sl], n[sl])
                current = total_gain(shift(b, r), mu[sl], n[sl])
                ridge += anchor
                full += current
                components += terms @ gradient(b, r, mu[sl], n[sl])
                for j, c in enumerate(p):
                    omission[j] += current - total_gain(shift(b, r - c), mu[sl], n[sl])
            target = source[key][part]
            errors = [
                abs(ridge - target["ridge"]),
                abs(full - target["mixed"]),
                abs(components.sum() - (full - ridge)),
            ]
            require(max(errors) < 1.0e-7, errors)
            data[part] = dict(
                ridge=ridge,
                mixed=full,
                maxError=float(max(errors)),
                events=int(n.sum()),
                attribution=components.tolist(),
                omission=omission.tolist(),
            )
            del X, mu, n
    for key in a.SCENARIOS:
        require(
            sum(row["events"] for row in block[key].values()) == events,
            "Missing labels",
        )
    print("Checked", year, flush=True)
    return block


def summarize(rows, key):
    n = sum(b["events"] for b in rows)
    grand = np.zeros(len(FAMILY))
    pairs = {}
    parts = {}
    for part, axes in model.PAIRS.items():
        parts[part] = {}
        samples = [b[key][part] for b in rows]
        terms = np.array([v["attribution"] for v in samples])
        effect = terms.sum(axis=2)
        omit = np.array([v["omission"] for v in samples])
        grand += terms.sum(axis=(0, 1))
        parts[part] = {
            "perEvent": float(effect.sum() / n),
            "families": dict(
                zip(FAMILY, (terms.sum(axis=(0, 1)) / n).tolist(), strict=True)
            ),
        }
        for i, _ in enumerate(axes):
            pairs[f"{part}{i + 1}"] = dict(
                perEvent=float(effect[:, i].sum() / n),
                positive=int((effect[:, i] > 0).sum()),
                omission=float(omit[:, i].sum() / n),
                omissionPositive=int((omit[:, i] > 0).sum()),
                families=dict(
                    zip(FAMILY, (terms[:, i].sum(axis=0) / n).tolist(), strict=True)
                ),
            )
    return {
        "events": n,
        "gain": float(grand.sum() / n),
        "families": dict(zip(FAMILY, (grand / n).tolist(), strict=True)),
        "parts": parts,
        "pairs": pairs,
    }


def main():
    require(
        a.digest(HERE / "PLAN.md") == (HERE / "PLAN.sha256").read_text().split()[0],
        "Plan changed",
    )
    lock = a.read(a.DECISION)
    require(lock["chosen"] == "mixed", "Wrong choice")
    for p in ["model.py", "archive.py"]:
        require(
            lock["sha256"][str((a.HOME / p).relative_to(a.ROOT))]
            == a.digest(a.HOME / p),
            "Changed study code",
        )
    with ProcessPoolExecutor(max_workers=2) as pool:
        blocks = list(pool.map(run_block, YEARS))
    out = {
        "status": "post hoc attribution at fixed parameters",
        "plan": a.digest(HERE / "PLAN.md"),
        "choice": a.digest(a.DECISION),
        "axes": model.PAIRS,
        "weights": FAMILY,
        "blocksInTotalNats": blocks,
    }
    for phase, rows in [("replay", blocks[:-1]), ("extension", blocks[-1:])]:
        out[phase] = {k: summarize(rows, k) for k in a.SCENARIOS}
        for k in a.SCENARIOS:
            print(phase, k, out[phase][k]["gain"], out[phase][k]["families"])
    a.save(HERE / "effects.json", out)


if __name__ == "__main__":
    main()
