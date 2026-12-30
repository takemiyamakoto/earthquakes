"""Human-readable tables generated only from saved results."""

from checks import read, HERE

SCENES = ("revised", "delayed")
HEAD = {"replay": "2014–25", "extension": "2026 to December 21"}
NAMES = {
    "intercept": "Intercept only",
    "noForecast": "Remove forecast terms",
    "noReports": "Remove all direct and engineered terms",
    "noEngineered": "Remove engineered sequence terms",
    "noSpatial": "Remove spatial history",
    "noErrors": "Remove earlier fixed errors",
    "noOutlook": "Remove Outlook contrast",
}
FAMILY = {
    "forecast": "Forecast terms",
    "direct": "Direct recent summaries",
    "engineered": "Engineered sequence",
    "spatial": "Local history",
    "reports": "Reporting flags",
    "intercept": "Intercept",
    "steady": "Steady rate",
    "activity": "Catalog activity",
    "mixture": "Magnitude and depth",
    "errors": "Earlier errors",
}


def display(x):
    return f"{x * 1e6:+.0f}" if abs(x) >= 0.5e-6 else "0"


def point(v):
    return display(v["gain"])


def interval(v):
    if "interval" not in v:
        return "—"
    a, b = v["interval"]
    return f"[{display(a)}, {display(b)}]"


def table(headers, rows):
    lines = [headers, ["---"] + ["---:"] * (len(headers) - 1), *rows]
    assert all(len(row) == len(headers) for row in lines)
    return "\n".join("| " + " | ".join(map(str, row)) + " |" for row in lines)


def render():
    increments = read("increments.json")
    attr, refits, flat, contrast = [
        read(k + ".json") for k in ("attribution", "refits", "flat", "contrast")
    ]
    lines = [
        "# Matched ridge diagnostics",
        "All score entries are **millionths of a nat per M5+ event**. For example, +7354 means +0.007354. "
        "Higher is better. Both reporting scenarios have the same labels. "
        "[Methods and conclusions](README.md) · [Path accounting](attribution.json) · [Refits](refits.json) · [Flat comparison](flat.json)",
        "Intervals give the central 95% of all six-window paired draws. The extension contains only one partial fitting period. "
        "A blank range indicates that whole-window uncertainty cannot be estimated there.",
    ]
    for phase, name in HEAD.items():
        lines.append("## " + name)
        rows = []
        for s in SCENES:
            f = flat[phase][s]
            for key, title in (
                ("folded", "Folded"),
                ("flat", "Flat"),
                ("omit", "Omitted"),
                ("foldedMinusFlat", "Folded − flat"),
                ("flatMinusOmit", "Flat − omitted"),
                ("foldedMinusOmit", "Folded − omitted"),
            ):
                r = f[key]
                rows.append([title, s, point(r), interval(r), r["wins"]])
        lines.extend(
            [
                "### Daily Outlook controls",
                "The first three forecasts compare with Soon. The differences use two refitted corrections on the same events.",
                table(
                    ["Forecast", "Reports", "Gain", "Range", "Positive blocks"], rows
                ),
            ]
        )
        for h in ("1", "7", "30"):
            d = attr[phase][h]
            lines.extend(
                [
                    "### " + ("24 hours" if h == "1" else h + " days"),
                    f"{d['revised']['n']:,} events in {d['revised']['windows']} fitting windows.",
                ]
            )
            rows = []
            for k, label in (
                ("mixed", "Makoto mix"),
                ("ridge", "Ridge"),
                ("dynamic", "Dynamic ridge"),
                ("fixed", "Fixed ridge"),
                ("totals", "World totals"),
                ("placement", "Within-issue placement"),
                ("first", "First log term"),
                ("repeat", "Repeat log term"),
                ("penalty", "Exposure term"),
            ):
                row = [label]
                for s in SCENES:
                    a = d[s][k]
                    row.extend([point(a), interval(a), a["wins"]])
                rows.append(row)
            lines.extend(
                [
                    "#### Count gain over Soon",
                    "Dynamic plus fixed, totals plus placement, and the three count terms each sum to ridge before rounding.",
                    table(
                        [
                            "Measure",
                            "Revised",
                            "Range",
                            "Wins",
                            "Delayed",
                            "Range",
                            "Wins",
                        ],
                        rows,
                    ),
                ]
            )
            rows = []
            for k, label in NAMES.items():
                row = [label]
                for s in SCENES:
                    a = refits[phase][h][s][k]
                    row.extend(
                        [
                            point(a["vsSoon"]),
                            point(a["fullMinus"]),
                            interval(a["fullMinus"]),
                            a["fullMinus"]["wins"],
                        ]
                    )
                rows.append(row)
            lines.extend(
                [
                    "#### Retraining",
                    "Each reduced score compares with Soon. A positive difference and each win favor full ridge over that reduced fit.",
                    table(
                        [
                            "Fit",
                            "Revised",
                            "Difference",
                            "Range",
                            "Wins",
                            "Delayed",
                            "Difference",
                            "Range",
                            "Wins",
                        ],
                        rows,
                    ),
                ]
            )
            rows = []
            for part in ("dynamic", "fixed"):
                for k in d["revised"][part]["groups"]:
                    row = [part + " · " + FAMILY[k]]
                    for s in SCENES:
                        a = d[s][part]["groups"][k]
                        row.extend([point(a), interval(a), a["wins"]])
                    rows.append(row)
            lines.extend(
                [
                    "#### Fixed-coefficient decomposition",
                    "These additive allocations depend on the fitted coefficients and the chosen path. They need not agree with the effects of refitting.",
                    table(
                        [
                            "Population and group",
                            "Revised",
                            "Range",
                            "Wins",
                            "Delayed",
                            "Range",
                            "Wins",
                        ],
                        rows,
                    ),
                ]
            )
            rows = []
            for s in SCENES:
                for name, comparison in increments[phase][h][s].items():
                    q = comparison["all"]
                    rows.append(
                        [
                            s,
                            "Mix" if name == "mixed" else "CART",
                            point(q["alignment"]),
                            point(q["cost"]),
                            point(q["gain"]),
                            interval(q["gain"]),
                            q["gain"]["wins"],
                        ]
                    )
            lines.extend(
                [
                    "#### Additional nonlinear correction",
                    "The incremental gain over ridge equals residual alignment minus the cost of moving the rates. Both use the same original fitted rules.",
                    table(
                        [
                            "Reports",
                            "Model",
                            "Alignment",
                            "Cost",
                            "Net",
                            "Range",
                            "Wins",
                        ],
                        rows,
                    ),
                ]
            )
            c = contrast[phase][h]
            lines.extend(
                [
                    "#### Dynamic Outlook contrast",
                    "Nominal log slopes in chronological order, "
                    + ", ".join(f"{x:+.4f}" for x in c["slopes"])
                    + ". "
                    "The comparison uses the compressed ratio. The last column allocates the gain of input 21 relative to all events at this horizon.",
                    table(
                        [
                            "Ratio of Soon to folded Outlook",
                            "Reports",
                            "Cell issues",
                            "Observed",
                            "Soon",
                            "Ridge",
                            "Contribution",
                        ],
                        [
                            [
                                label,
                                s,
                                f"{b['cellIssues']:,}",
                                b["events"],
                                f"{b['soon']:.1f}",
                                f"{b['ridge']:.1f}",
                                display(b["gain"]),
                            ]
                            for s in SCENES
                            for k, label in (
                                ("belowHalf", "Below half"),
                                ("withinFactorTwo", "Half to double"),
                                ("aboveDouble", "Above double"),
                            )
                            for b in [c[s][k]]
                        ],
                    ),
                ]
            )
    return "\n\n".join(lines) + "\n"


if __name__ == "__main__":
    out = HERE / "tables.md"
    text = render()
    if out.exists():
        if out.read_text() != text:
            raise ValueError("Changed tables")
    else:
        with out.open("x") as f:
            f.write(text)
