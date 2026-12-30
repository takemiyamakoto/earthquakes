"""Post hoc accounting on the previously identified 17 July cell only."""

import math

from basis import (
    data,
    old_effect,
    pair_fields,
    predictor_parts,
    output,
    NAMES,
    SCENARIOS,
    np,
    require,
    HERE,
    parent,
)
from study_transfer import OUT, OLD, read, save


def row(rows, t, c):
    left, right = rows["day"].searchsorted([t, t + 1])
    candidates = rows[left:right]
    sample = candidates[candidates["cell"] == c]
    require(len(sample) == 1, "Unmatched cell")
    return sample.copy()


def main():
    issue = read(HERE.parent / "diagnosis/comparison.json")["traces"]["cart"]
    require(
        issue["date"] == "2026-07-17" and issue["cell"] == 81186, "Different focal cell"
    )
    t = data.daynum(2026, 7, 17)
    cell = issue["cell"]
    report = read(OUT / "2026.json")
    weights = {k: np.array(v) for k, v in report["weights"]["dynamic"].items()}
    m = read(data.OUT / "models/1-2026-dynamic.json")
    active = read(OLD / "models/1/2026/active.json")
    evidence = dict(
        date=issue["date"], cell=cell, events=issue["events"], status="post hoc"
    )
    for s, scenario in enumerate(SCENARIOS):
        r = row(data.dynamic(1, 2026, s), t, cell)
        prior = row(data.table("delayed" if s else "active", 1, 2026), t, cell)
        require(
            r["z"][0, 24] == 32
            and abs(float(r["mu"][0]) - issue["soon"]) < 1e-12
            and r["n"][0] == issue["events"],
            "Report or outcomes mismatch",
        )
        x = r["z"].astype(float) / 32
        old = old_effect(active, prior["x"])
        anchor, mixture, tree = pair_fields(m, x)
        X, refs = predictor_parts(anchor, old, mixture, tree)
        predictions = output(X, refs, weights)[0]
        require(
            np.max(abs(parent.predict(m, x)["mixed"] - refs["mixed"])) < 1e-12,
            "Parent response mismatch",
        )
        mu = float(r["mu"][0])
        y = issue["events"]
        rates = {k: mu * math.exp(v) for k, v in zip(NAMES, predictions, strict=True)}
        require(
            abs(rates["originalDeep"] - issue["deep"]["expected"]) < 1e-12
            and abs(rates["originalCart"] - issue["cart"]["expected"]) < 1e-12,
            "Earlier rates differ",
        )
        local = (
            y * math.log(rates["transfer"] / rates["mixed"])
            + rates["mixed"]
            - rates["transfer"]
        )
        pooled = report[scenario]["gains"]
        n = report[scenario]["events"]
        total = pooled["transfer"] - pooled["mixed"]
        contributions = (X[0] * weights["transfer"]).tolist()
        expected = mu * math.exp(
            max(-0.64, min(0.64, anchor[0] + max(-0.35, min(0.35, sum(contributions)))))
        )
        require(
            abs(expected - rates["transfer"]) < 1e-12, "Transfer correction mismatch"
        )
        evidence[scenario] = dict(
            expected=rates,
            logParts=contributions,
            transferMinusMix=local,
            allCells=total,
            omitCell=(total - local) / (n - y),
            remainingEvents=n - y,
        )
        print(
            scenario,
            rates["transfer"],
            rates["mixed"],
            local,
            total,
            (total - local) / (n - y),
        )
    save(OUT / "focal.json", evidence)


if __name__ == "__main__":
    main()
