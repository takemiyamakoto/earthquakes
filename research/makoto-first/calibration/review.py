"""Portable cross-checks and tables from the compact records. Standard library only."""

import hashlib
import json
import math
from pathlib import Path
import sys

ROOT = Path(__file__).resolve().parent
PHASES = {"dev": "2008–13", "replay": "2014–25", "extension": "Partial 2026"}
PERIODS = {
    "dev": [2008, 2010, 2012],
    "replay": list(range(2014, 2026, 2)),
    "extension": [2026],
}
KNOTS = [-20, -16, -12, -9, -6, -4, -2, 0, 2, 4, 6]
MODELS = {"Soon": "Soon", "ridge": "Ridge", "cart": "CART", "makoto": "Makoto"}
SCENARIOS = ["revised", "delayed"]
SPANS = ["1", "7", "30"]
BANDS = [
    "<0.0001%",
    "0.0001–0.001%",
    "0.001–0.01%",
    "0.01–0.1%",
    "0.1–1%",
    "1–5%",
    "5–10%",
    "10–25%",
    "25–50%",
    "≥50%",
]


def read(file):
    return json.loads((ROOT / file).read_bytes())


def check(condition, reason):
    if not condition:
        raise ValueError(reason)


def equal(x, y, eps=1e-9):
    if isinstance(x, (tuple, list)):
        for a, b in zip(x, y, strict=True):
            equal(a, b, eps)
    else:
        check(abs(x - y) < eps, (x, y, eps))


def digest(name):
    return hashlib.sha256((ROOT / name).read_bytes()).hexdigest()


def lock():
    for name in ("PLAN", "lock"):
        expected, file = (ROOT / (name + ".sha256")).read_text().split()
        check(digest(file) == expected, file)
    for name, sha in read("lock.json").items():
        check(digest(name) == sha, name)


def summed(rows):
    return list(map(math.fsum, zip(*rows, strict=True)))


def independent(history):
    """Solve the penalized tridiagonal fit by elimination."""
    n = len(KNOTS)
    g, main, upper = [], [], []
    for k in range(n):
        a, b, c = [math.fsum(t[k][j] for t in history) for j in range(3)]
        g.append(a)
        main.append(b + 18 + (44 if k in (0, n - 1) else 88))
        upper.append(c - 44)
    for k in range(1, n):
        v = upper[k - 1] / main[k - 1]
        main[k] -= v * upper[k - 1]
        g[k] -= v * g[k - 1]
    coef = [0.0] * n
    for k in reversed(range(n)):
        rest = 0.0 if k == n - 1 else upper[k] * coef[k + 1]
        coef[k] = (g[k] - rest) / main[k]
    for k, c in enumerate(coef):
        coef[k] = min(0.8, max(-0.8, c))
        if k:
            low = coef[k - 1] - 0.19 * math.log(2) * (KNOTS[k] - KNOTS[k - 1])
            coef[k] = max(coef[k], low)
    return coef


def band(rows, i):
    return rows[8 + 13 * i : 8 + 13 * (i + 1)]


def measure(x):
    check(len(x) == 138, "record width")
    n, z = map(math.fsum, zip(*[(band(x, i)[0], band(x, i)[2]) for i in range(10)]))

    def metrics(col, off):
        err = math.fsum(
            abs(band(x, i)[col + 1] - band(x, i)[col + 2]) for i in range(10)
        )
        return [x[off] / n * 1e6, x[off + 1] / z, err / z]

    base = metrics(0, 1)
    new = metrics(7, 3)
    change = [base[0] - new[0], new[1] - base[1], base[2] - new[2]]
    return dict(original=base, curve=new, prior=metrics(10, 5), gain=change)


def check_rows(records, scores):
    totals = {}
    cases = 0
    for h in SPANS:
        for s, scenario in enumerate(SCENARIOS):
            for i, model in enumerate(MODELS):
                history = []
                for period in PHASES:
                    raw = records[period][h]
                    check(list(raw) == list(map(str, PERIODS[period])), "fit order")
                    ys = []
                    for y, window in raw.items():
                        check(
                            window["earlier"] == (int(y) - 2 if y != "2008" else None),
                            "earlier",
                        )
                        equal(independent(history), window["beta"][s][i], 1e-12)
                        history.append(window["stats"][s][i])
                        check(
                            max(window["numpyError"], window["baseError"]) <= 1e-7,
                            "simulation",
                        )
                        for r in window["annual"].values():
                            x = r["totals"][s][i]
                            ys.append(x)
                            for j in (0, 7, 10):
                                equal(
                                    sum(band(x, t)[j] for t in range(10)),
                                    130392 * r["issues"],
                                )
                                equal(
                                    sum(band(x, t)[j + 2] for t in range(10)),
                                    r["occupied"],
                                )
                    t = summed(ys)
                    totals[period, h, scenario, model] = t
                    expected = scores[period][h][scenario][model]
                    for key, value in measure(t).items():
                        equal(value, expected[key])
                    win = [sum(measure(v)["gain"][j] > 0 for v in ys) for j in range(3)]
                    equal(win, expected["wins"])
                    for name, idx in (("rare", range(3)), ("high", [9])):
                        a = summed([band(t, k) for k in idx])
                        e = expected[name]
                        equal(
                            a[:7],
                            [
                                e[k]
                                for k in (
                                    "cells",
                                    "original",
                                    "occupied",
                                    "curve",
                                    "prior",
                                    "brierSaved",
                                    "logGain",
                                )
                            ],
                            1e-8,
                        )
                    equal(band(t, 9)[7:10], expected["newHigh"])
                    equal(t[0], expected["expectedCount"], 1e-8)
                    cases += 1
    check(cases == 72, "incomplete")
    return totals


def passed(run):
    r, e = run
    return (
        r["wins"][0] >= 8
        and r["gain"][2] > 0
        and min(e["gain"]) > 0
        and all(min(pair) > 0 for key in ("year", "block") for pair in r[key][:2])
    )


def sign(v):
    return f"{v:+.6f}".replace("-", "−")


def chances(v, n):
    return f"{100 * v / n:.5g}%" if n else "—"


def report(scores, totals, decision):
    out = [
        "# Calibration comparisons",
        "",
        "[Summary](README.md) · [Reproduction](METHODS.md) · [Plan](PLAN.md)",
        "",
        "Each change compares a curve with its own original probability on",
        "identical cells. Positive numbers favor recalibration. Brier changes",
        "are per million cell forecasts. Log gains are nats per occupied",
        "cell and band changes use absolute errors per occupied cell.",
        "Soon has identical inputs in both reporting conditions and appears once.",
        "",
    ]
    for phase, label in PHASES.items():
        out += [
            "## " + label,
            "",
            "| Days | Reports | Model | Brier | Log | Band | Brier years won |",
            "| ---: | --- | --- | ---: | ---: | ---: | ---: |",
        ]
        for h in SPANS:
            for s in SCENARIOS:
                for k, model in MODELS.items():
                    if s == "delayed" and k == "Soon":
                        continue
                    r = scores[phase][h][s][k]
                    delta = " | ".join(map(sign, r["gain"]))
                    out.append(f"| {h} | {s} | {model} | {delta} | {r['wins'][0]} |")
        out.append("")
    out += [
        "## Sensitivity in 2014–25",
        "",
        "Paired central 95% ranges. The annual and two-year draws change",
        "the event denominator and bands together. Each decision uses both",
        "reporting conditions and the partial 2026 checks.",
        "",
    ]
    for h in SPANS:
        out += [
            f"### {h} day windows",
            "",
            "| Reports | Model | Metric | Calendar year | Two-year block |",
            "| --- | --- | --- | --- | --- |",
        ]
        yes = []
        for k, model in MODELS.items():
            both = all(
                passed([scores[t][h][s][k] for t in ("replay", "extension")])
                for s in SCENARIOS
            )
            check(both == decision[h][k], "decision mismatch")
            if both:
                yes.append(model)
            for s in SCENARIOS:
                if s == "delayed" and k == "Soon":
                    continue
                r = scores["replay"][h][s][k]
                for j, q in enumerate(("Brier", "Log", "Band")):
                    row = " | ".join(
                        " to ".join(map(sign, r[scheme][j]))
                        for scheme in ("year", "block")
                    )
                    out.append(f"| {s} | {model} | {q} | {row} |")
        out += [
            "",
            (
                "Models passing both conditions include " + ", ".join(yes) + "."
                if yes
                else "No model passed both conditions."
            ),
            "",
        ]
    out += [
        "## Makoto by original probability",
        "",
        "These 2014–25 groups use the **original** probabilities throughout.",
        "The final columns regroup by the new probabilities and show how",
        "membership changed. Each upper endpoint is excluded.",
        "",
    ]
    for h in SPANS:
        for s in SCENARIOS:
            out += [
                f"### {h} days with {s} reports",
                "",
                "| Band | Original cells | Occupied | Observed | Original mean | New mean | Regrouped cells | Regrouped occupied | Regrouped mean |",
                "| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |",
            ]
            for j, edge in enumerate(BANDS):
                values = band(totals["replay", h, s, "makoto"], j)
                n, a, z, c = values[:4]
                nn, v, obs = values[7:10]
                out.append(
                    f"| {edge} | {int(n):,} | {int(z):,} | {chances(z, n)} | {chances(a, n)} | {chances(c, n)} | {int(nn):,} | {int(obs):,} | {chances(v, nn)} |"
                )
            out.append("")
    return "\n".join(out)


def upstream(records, scores):
    """Optional repository comparison with the prior release."""
    earlier = ROOT.parents[1] / "makoto-horizons"
    maximum = 0.0
    for phase in PHASES:
        audited = read(earlier / f"audit/{phase}.json")["blocks"]
        original = read(earlier / f"results/{phase}.json")
        for h in SPANS:
            for y, block in records[phase][h].items():
                check(
                    audited[y]["scores"][h]["sha256"] == block["upstream"], "score tape"
                )
            current = scores[phase][h]
            for s in SCENARIOS:
                prior = original[s][h]
                for key in ("issues", "events", "occupied"):
                    equal(prior[key], current[key])
                for model in MODELS:
                    key = model if model == "Soon" else "separate-" + model
                    old = prior["methods"][key]
                    values = current[s][model]
                    baseline = [
                        old["brier"],
                        old["log"] / prior["occupied"],
                        old["error"],
                        old["expected"],
                    ]
                    observed = values["original"] + [values["expectedCount"]]
                    equal(baseline, observed, 1e-7)
                    maximum = max(
                        maximum,
                        max(
                            abs(a - b) for a, b in zip(baseline, observed, strict=True)
                        ),
                    )
    print(
        f"All earlier tapes and score summaries matched, maximum absolute error {maximum:.3g}."
    )


def main():
    lock()
    records = {p: read(f"{p}.json") for p in PHASES}
    scores = {p: read(f"{p}-scores.json")["results"] for p in PHASES}
    if sys.argv[1:] == ["upstream"]:
        upstream(records, scores)
    decision = read("extension-scores.json")["pass"]
    document = report(scores, check_rows(records, scores), decision)
    path = ROOT / "tables.md"
    if sys.argv[1:] == ["create"] and not path.exists():
        with path.open("x") as f:
            f.write(document)
    check(path.read_text() == document, "table mismatch")
    print(
        "Checked fit histories, scores, decisions and tables for all 72 forecast comparisons."
    )


if __name__ == "__main__":
    main()
