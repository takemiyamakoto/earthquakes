"""Render and cross-check the main M3 comparison using only the portable JSON."""

import json
from math import fsum, isclose
from pathlib import Path

BASE = Path(__file__).resolve().parent / "results"
PHASES = {
    "replay": "2014–25",
    "extension": "Partial 2026",
    "dev": "Development 2010–13",
}
DAYS = ("1", "7", "30")
MODES = ("revised", "delayed")
ANCHOR = "oldMakoto"
NAMES = {
    "Soon": "Soon",
    "priorRidge": "Earlier ridge",
    "priorCart": "Earlier CART",
    "oldRidge": "Two-part ridge",
    "oldCart": "Two-part CART",
    ANCHOR: "Two-part Makoto",
    "stateRidge": "State ridge",
    "stateCart": "State CART",
    "stateMakoto": "State Makoto",
}
for strength in ("half", "full"):
    for suffix, tag in (
        ("Mask", "masked"),
        ("Ridge", "ridge"),
        ("Cart", "CART"),
        ("Makoto", "Makoto"),
        ("Shift", "28-day shift"),
        ("Transfer", "on Soon"),
    ):
        NAMES[strength + suffix] = strength.title() + " · " + tag


def read(name):
    return json.loads((BASE / f"{name}.json").read_bytes())


def same(a, b):
    if not isclose(a, b, abs_tol=1.0e-7, rel_tol=0):
        raise ArithmeticError((a, b))


def signed(x):
    return f"{x:+.6f}"


def limits(x):
    return "—" if x is None else f"[{signed(x[0])}, {signed(x[1])}]"


def status(x):
    return "Pass" if x else "Fail"


def table(lines, header, rows):
    lines.append("| " + " | ".join(header) + " |")
    lines.append("| --- |" + " ---: |" * (len(header) - 1))
    for row in rows:
        if len(row) != len(header):
            raise ValueError("Incorrect table width")
        lines.append("| " + " | ".join(map(str, row)) + " |")
    lines.append("")


def conditions(d):
    for h in DAYS:
        for mode in MODES:
            yield h, mode, d[h][mode]


def verify(r, order, chosen):
    n = r["events"]
    models = r["methods"]
    selected = models[chosen]
    if set(order) != set(models) or r["cells"] != 130392 * r["issues"]:
        raise ValueError("Unexpected method list or grid size")
    slots, events, _, occupied, links, _ = r["support"]
    if not 0 < occupied <= events <= n or not occupied <= slots <= min(
        links, r["cells"]
    ):
        raise ValueError("Invalid M3 support")
    for j, k in enumerate(order):
        row = models[k]
        same(row["gain"], row["rate"] + row["placement"])
        same(row["gain"] * n, row["score"] - models["Soon"]["score"])
        same(
            row["gain"] * n,
            row["first"] + row["repeat"] + models["Soon"]["expected"] - row["expected"],
        )
        same(row["change"], selected["gain"] - row["gain"])
        same(row["brierSaved"], row["brier"] - selected["brier"])
        same(row["logGain"], (selected["log"] - row["log"]) / r["occupied"])
        same(fsum(a[0] for a in row["bands"]), r["cells"])
        same(fsum(a[1] for a in row["bands"]), row["occupied"])
        same(fsum(a[2] for a in row["bands"]), r["occupied"])
        for group in ("sectors", "windows"):
            same(fsum(a[0] for a in r[group]), n)
            same(fsum(a[j + 1] for a in r[group]), n * row["gain"])
        same(
            fsum(a["events"] * a["gains"][j] for a in r["years"].values()),
            n * row["gain"],
        )


def introduction(lines, data, verdict, lock):
    opt = lock["choice"]
    choice = opt + "Makoto"
    main = data["replay"]
    ext = data["extension"]
    lines.extend(
        [
            "# Does the M3 correction improve the M5+ forecast?",
            "",
            "[Study](../README.md) · [Plan](../PLAN.md) · [Equations](../settings.md) · [Choice](choice.json) · [Decision](verdict.json)",
            "",
            "The comparison starts with the previous two-part Makoto forecast. The added model can change a cell only when an eligible M3.00–3.99 report lies within 100 km of its center in the preceding seven days. The new ridge and CART receive the same inputs. Positive differences favor the selected correction.",
            "",
            f"**Daily counts.** In 2014–25 the {opt}-strength correction changed the score by "
            + " and ".join(
                f"{signed(main['1'][s]['methods'][ANCHOR]['change'])} with {s} reports"
                for s in MODES
            )
            + " in nats per M5+ event. The threshold for a material gain was +0.005. Both reporting conditions are required. The historical comparisons are exploratory.",
            "",
        ]
    )
    table(
        lines,
        ["Days", "Count criteria", "Probability criteria"],
        [
            [
                h,
                status(verdict["passed"]["count"][h]),
                status(verdict["passed"]["calibration"][h]),
            ]
            for h in DAYS
        ],
    )
    lines.extend(
        [
            "### The increment over the starting model",
            "",
            "The 95% paired ranges resample region-quarters or entire two-year fitting windows. The extension has only one fitting window. The last daily, weekly and 30-day issues cover data through December 21, December 16 and November 26, 2026 respectively.",
            "",
        ]
    )
    table(
        lines,
        ["Days", "Reports", "2014–25", "Region-quarter", "Whole window", "2026"],
        (
            [
                h,
                mode,
                signed(b["change"]),
                limits(b["regions"]),
                limits(b["blocks"]),
                signed(ext[h][mode]["methods"][ANCHOR]["change"]),
            ]
            for h, mode, r in conditions(main)
            for b in [r["methods"][ANCHOR]]
        ),
    )
    lines.extend(
        [
            "### Where the gain comes from",
            "",
            "Each row adds the previous two-part gain against Soon, the change from fitting the M3 ridge, then the additional change from Makoto’s nonlinear terms. Their sum is the selected model’s gain against Soon. The final column compares the selected method directly with matched CART. All entries are nats per recorded event.",
            "",
        ]
    )
    table(
        lines,
        [
            "Period",
            "Days",
            "Reports",
            "Starting gain",
            "Ridge increment",
            "Makoto increment",
            "Total",
            "Selected − CART",
        ],
        (
            [
                PHASES[p],
                h,
                s,
                signed(b),
                signed(ridge - b),
                signed(win - ridge),
                signed(win),
                signed(m[opt + "Cart"]["change"]),
            ]
            for p in ("replay", "extension")
            for h, s, r in conditions(data[p])
            for m in [r["methods"]]
            for b, ridge, win in [
                (m[ANCHOR]["gain"], m[opt + "Ridge"]["gain"], m[choice]["gain"])
            ]
        ),
    )
    lines.extend(
        [
            "### Count gain and calibration against the starting model",
            "",
            "The count columns use the same denominators as above. The remaining columns measure changes in top-area coverage and probability scores. A positive value means fewer misses, less squared error or a higher binary log score.",
            "",
        ]
    )
    table(
        lines,
        [
            "Period",
            "Days",
            "Reports",
            "Rate",
            "Placement",
            "Fewer misses",
            "Brier saved",
            "Binary gain",
        ],
        (
            [
                PHASES[p],
                h,
                s,
                signed(a["rate"] - b["rate"]),
                signed(a["placement"] - b["placement"]),
                b["misses"] - a["misses"],
                signed(b["brierSaved"]),
                signed(b["logGain"]),
            ]
            for p in ("replay", "extension")
            for h, s, r in conditions(data[p])
            for a, b in [(r["methods"][choice], r["methods"][ANCHOR])]
        ),
    )
    lines.extend(
        [
            "### Which requirements failed?",
            "",
            "Count criteria compare the selected correction with nine references. The material, year, sector, omission and miss checks use two-part Makoto as the starting forecast. Total means expected counts within 5% of observations. Each list below gives the failures. A dash means none.",
            "",
        ]
    )

    def failures(d, tag):
        return (
            ", ".join(NAMES[k] for k in verdict["controls"] if not d["tests"][k + tag])
            or "—"
        )

    table(
        lines,
        [
            "Days",
            "Reports",
            "Other count checks",
            "Region-quarter",
            "Whole window",
            "2026 comparison",
            "Probability criteria",
        ],
        (
            [
                h,
                s,
                ", ".join(
                    k
                    for k in ("material", "years", "sectors", "omit", "total", "misses")
                    if not d["tests"][k]
                )
                or "—",
                failures(d, "Regions"),
                failures(d, "Blocks"),
                failures(d, "Extension"),
                status(d["calibration"]),
            ]
            for h, s, d in conditions(verdict["details"])
        ),
    )
    lines.extend(
        [
            "Probability criteria require lower Brier loss and higher binary log score than two-part Makoto in both periods, with positive lower bounds on both paired gains in the main period. No result is a prospective test or a basis for a hazard assessment.",
            "",
        ]
    )


def sources(lines, data, choice):
    c = read("coverage")
    lines.extend(
        [
            "## Input coverage and concentration",
            "",
            f"The [M3 catalog](coverage.json) retained {c['records']:,} of {c['rows']:,} rows. It excluded {c['outsideQuery']} outside the magnitude and type selection and {c['earlierID']} already present in an earlier catalog. Coverage varies sharply. Recorded activity mixes detection and seismicity. Missing reports leave the starting model unchanged.",
            "",
            "Cells below count distinct cells with a smaller report each year. This differs from the larger set eligible through nearby reports at issue time. The final year ends December 21 UTC.",
            "",
        ]
    )
    table(
        lines,
        ["Year", "M3.00–3.99", "M3.50–3.99", "Cells"],
        (
            [y, f"{v['rows']:,}", f"{v['large']:,}", f"{v['cells']:,}"]
            for y, v in c["years"].items()
        ),
    )
    lines.extend(
        [
            "### How much of the grid could change?",
            "",
            "Eligible cell-issues have at least one qualifying report. Report links count each report once per affected cell and issue. One origin may supply many links. The global model and its starting forecast agree outside the eligible set. All observations remain in the main comparison.",
            "",
            "Expected counts below cover only eligible cell-issues. The conditional gain divides the entire score difference by the events inside that set. It does not estimate the effect of extending catalog coverage.",
            "",
        ]
    )
    table(
        lines,
        [
            "Period",
            "Days",
            "Reports",
            "Links",
            "Eligible cell-issues",
            "Grid share",
            "Events",
            "Event share",
            "Base expected",
            "Selected expected",
            "Conditional gain",
        ],
        (
            [
                label,
                h,
                s,
                f"{links:,.0f}",
                f"{slots:,.0f}",
                f"{slots / r['cells']:.4%}",
                int(n),
                f"{n / r['events']:.2%}",
                f"{expected:.2f}",
                f"{expected + m[choice]['expected'] - m[ANCHOR]['expected']:.2f}",
                signed(m[ANCHOR]["change"] * r["events"] / n),
            ]
            for p, label in PHASES.items()
            for h, s, r in conditions(data[p])
            for m in [r["methods"]]
            for slots, n, expected, _, links, _ in [r["support"]]
        ),
    )


def parameters(lines, lock, data):
    lines.extend(
        [
            "## Model choice and coefficients",
            "",
            "Only the adjustment strength was selected. The mean gives equal weight to the six development comparisons against two-part Makoto. Both candidates remain in every table. Models for each even January used earlier completed blocks only.",
            "",
        ]
    )
    for strength, gains in lock["gains"].items():
        for g, (_, _, r) in zip(gains, conditions(data["dev"]), strict=True):
            same(
                g,
                r["methods"][strength + "Makoto"]["gain"]
                - r["methods"][ANCHOR]["gain"],
            )
    table(
        lines,
        [
            "Strength",
            "1 d revised",
            "1 d delayed",
            "7 d revised",
            "7 d delayed",
            "30 d revised",
            "30 d delayed",
            "Mean",
        ],
        (
            [k, *map(signed, v), signed(fsum(v) / len(v))]
            for k, v in lock["gains"].items()
        ),
    )
    lines.extend(
        [
            "Training rows group identical predictor codes. Expected and observed masses include a weight of one sixth per reporting condition and horizon. Nonlinear columns include all recovered units and leaves, before projection and shrinkage. Open a fit for exact coefficients, standardization, rules and projections.",
            "",
        ]
    )
    fits = [read(f"fits/{y}") for y in range(2010, 2028, 2)]
    table(
        lines,
        [
            "Fit",
            "Rows",
            "Expected",
            "Events",
            "Fisher steps",
            "CART columns",
            "Makoto columns",
        ],
        (
            [
                f"[{v['year']}](fits/{v['year']}.json)",
                f"{v['rows']:,}",
                f"{v['expected']:.2f}",
                f"{v['events']:.2f}",
                v["steps"],
                len(v["cart"]["alpha"]),
                len(v["makoto"]["alpha"]),
            ]
            for v in fits
        ),
    )
    lines.extend(
        [
            "The ridge coefficients act on the encoded and scaled predictors before clipping or multiplying by the chosen strength. The kernel term has a prior center of 1.5. Coefficients cannot be interpreted as causal effects.",
            "",
        ]
    )
    table(
        lines,
        [
            "Fit",
            "Intercept",
            "Kernel",
            "Rate",
            "Age",
            "Distance",
            "Magnitude",
            "Reports",
            "History",
            "Horizon",
        ],
        ([v["year"], *(f"{x:+.4f}" for x in v["beta"])] for v in fits),
    )


def instructions(lines):
    lines.extend(
        [
            "## Reading the detailed tables",
            "",
            "- Every count gain compares the sum of y log m − m with Soon and divides by recorded M5+ events. The raw score omits the common factorial term. Rate measures the daily or longer issue’s worldwide total. Placement measures its spatial distribution.",
            "- First and extra are total log-rate changes on observed first and subsequent events. Exposure is Soon’s expected count minus the forecast’s. These three terms sum to the total gain before division by events.",
            "- Count misses and occupied misses fall outside the 6,520 highest-mean cells at issue. An occupied cell-issue contains one or more events. Brier losses are per million cell-issues. Binary scores are totals and their gains are per occupied cell-issue. Band error sums absolute observed-minus-expected occupancy across bands, divided by occupied cells.",
            "- All paired gains favor the selected correction when positive. The 95% ranges use 2,000 region-quarter draws for counts, 2,000 worldwide quarter draws for probabilities and exhaustive ordered draws of complete fitting windows for counts. A dash denotes an unavailable range. Years and sectors won compare the selected count forecast with each row’s method.",
            "- Omission columns are paired gains after removing the one or ten region-quarters with most recorded events. Remaining events supply the denominator. They diagnose concentration and leave the primary comparison intact.",
            "- Masked keeps the eligibility indicator implicitly and omits short-term report characteristics. The shift uses reports from 28 days earlier. On Soon applies the same Makoto multiplier directly to Soon. The last two diagnostics did not select a model.",
            "- Both scenarios use revised upstream grids. The delayed simulation imposes assumed reporting lags on corrections, including six hours for M3.50–3.99 and 24 hours below M3.50. Scenarios and horizons share events. Do not add their sample sizes.",
            "",
        ]
    )


def detail(lines, phase, h, s, r, order, opt):
    chosen = opt + "Makoto"
    verify(r, order, chosen)
    m = r["methods"]
    a = m[chosen]
    _, _, _, occ, _, p = r["support"]
    lines.extend(
        [
            f"### {phase.title()} {h} day{'s' if h != '1' else ''} {s}",
            "",
            f"{r['issues']:,} issues · {r['cells']:,} cell forecasts · {r['events']:,} events · {r['occupied']:,} occupied · {r['quarters']} quarters",
            "",
            f"In the eligible set, {occ:,.0f} cell-issues were occupied. Two-part Makoto expected {p:.2f} and the selected correction expected {p + a['occupied'] - m[ANCHOR]['occupied']:.2f}.",
            "",
        ]
    )

    def name(k):
        return f"**{NAMES[k]}**" if k == chosen else NAMES[k]

    refs = [k for k in order if k != chosen]
    table(
        lines,
        [
            "Forecast",
            "Gain",
            "Raw score",
            "Expected",
            "Rate",
            "Placement",
            "First",
            "Extra",
            "Exposure",
            "Misses",
        ],
        (
            [
                name(k),
                signed(v["gain"]),
                f"{v['score']:.3f}",
                f"{v['expected']:.2f}",
                signed(v["rate"]),
                signed(v["placement"]),
                f"{v['first']:+.3f}",
                f"{v['repeat']:+.3f}",
                f"{m['Soon']['expected'] - v['expected']:+.3f}",
                v["misses"],
            ]
            for k in order
            for v in [m[k]]
        ),
    )
    table(
        lines,
        [
            "Reference",
            "Selected − reference",
            "Region-quarter",
            "Whole window",
            "Years won",
            "Sectors won",
            "Omit one",
            "Omit ten",
        ],
        (
            [
                name(k),
                signed(v["change"]),
                limits(v["regions"]),
                limits(v["blocks"]),
                v["betterYears"],
                v["betterSectors"],
                signed(a["omit1"] - v["omit1"]),
                signed(a["omit10"] - v["omit10"]),
            ]
            for k in refs
            for v in [m[k]]
        ),
    )
    table(
        lines,
        [
            "Forecast",
            "Expected occupied",
            "Binary score",
            "Brier × 10⁶",
            "Band error",
            "Occupied misses",
        ],
        (
            [
                name(k),
                f"{v['occupied']:.2f}",
                f"{v['log']:.3f}",
                f"{v['brier']:.6f}",
                f"{v['bandError']:.3%}",
                v["occupiedMisses"],
            ]
            for k in order
            for v in [m[k]]
        ),
    )
    table(
        lines,
        [
            "Reference",
            "Brier saved",
            "Brier quarter range",
            "Binary gain",
            "Binary quarter range",
        ],
        (
            [
                name(k),
                signed(v["brierSaved"]),
                limits(v["qBrier"]),
                signed(v["logGain"]),
                limits(v["qLog"]),
            ]
            for k in refs
            for v in [m[k]]
        ),
    )
    j = order.index(chosen)
    controls = [
        order.index(k) for k in (ANCHOR, "stateMakoto", opt + "Ridge", opt + "Cart")
    ]
    labels = [
        "Events",
        "vs Soon",
        "vs two-part Makoto",
        "vs state Makoto",
        "vs matched ridge",
        "vs matched CART",
    ]

    def group(n, vals):
        return [int(n), signed(vals[j]), *(signed(vals[j] - vals[k]) for k in controls)]

    table(
        lines,
        ["Issue year", *labels, "Brier saved vs base", "Binary gain vs base"],
        (
            [
                y,
                *group(v["events"], v["gains"]),
                signed(v["brier"][controls[0]]),
                signed(v["binary"][controls[0]]),
            ]
            for y, v in r["years"].items()
        ),
    )
    table(
        lines,
        ["Longitude", *labels],
        (
            [
                f"{i * 90 - 180}° to {i * 90 - 90}°",
                *group(v[0], [z / v[0] for z in v[1:]]),
            ]
            for i, v in enumerate(r["sectors"])
        ),
    )
    edges = ("0", "0.0001", "0.001", "0.01", "0.1", "1", "5", "10", "25", "50", "100")
    table(
        lines,
        ["Selected chance (%)", "Forecasts", "Mean (%)", "Observed (%)", "Occupied"],
        (
            [
                edges[i] + "–" + edges[i + 1],
                f"{n:,.0f}",
                f"{100 * e / n:.7f}" if n else "—",
                f"{100 * u / n:.7f}" if n else "—",
                int(u),
            ]
            for i, (n, e, u) in enumerate(a["bands"])
        ),
    )


def render():
    data = {p: read(p) for p in PHASES}
    verdict = read("verdict")
    lock = read("choice")
    order = verdict["order"]
    if list(NAMES) != order or lock["choice"] != verdict["choice"]:
        raise ValueError("Unexpected choice or forecast order")
    lines = []
    introduction(lines, data, verdict, lock)
    lines.extend(
        [
            "## Find a forecast comparison",
            "",
            "The linked tables give every forecast, paired comparison, annual and geographic result, omission test and probability band for the selected model.",
            "",
        ]
    )
    table(
        lines,
        ["Period", "Reports", "1 day", "7 days", "30 days"],
        (
            [
                title,
                s,
                *(
                    f"[{h} d](#{phase}-{h}-day{'s' if h != '1' else ''}-{s})"
                    for h in DAYS
                ),
            ]
            for phase, title in PHASES.items()
            for s in MODES
        ),
    )
    sources(lines, data, lock["choice"] + "Makoto")
    parameters(lines, lock, data)
    instructions(lines)
    for phase, title in PHASES.items():
        lines.extend([f"## [{title}]({phase}.json)", ""])
        for h, s, r in conditions(data[phase]):
            detail(lines, phase, h, s, r, order, lock["choice"])
    return "\n".join(lines)


if __name__ == "__main__":
    path = BASE / "summary.md"
    record = render().encode("utf-8")
    if path.exists():
        if path.read_bytes() != record:
            raise ValueError("Existing score ledger differs")
    else:
        with path.open("xb") as f:
            f.write(record)
