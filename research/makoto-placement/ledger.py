"""Rebuild the full descriptive ledger from portable records."""

from viewer import HERE, read

PHASES = ("replay", "extension")
LABEL = {"replay": "2014–25", "extension": "2026"}
ORDER = ("1", "7", "30")
MODES = ("revised", "delayed")


def table(keys, rows):
    return "\n".join(
        "| " + " | ".join(map(str, row)) + " |"
        for row in [keys, ["---"] * len(keys), *rows]
    )


def span(x):
    if x is None:
        return "—"
    return " to ".join(f"{v:+.6f}" for v in x)


def headline():
    d = []
    for phase in PHASES:
        paper = read("results/" + phase)
        for mode in MODES:
            for h in ORDER:
                r = paper[h][mode]
                d.append(
                    [
                        LABEL[phase],
                        mode.title(),
                        h,
                        f"{r['events']:,}",
                        *(
                            f"{r['methods'][k]['gain']:+.6f}"
                            for k in ("sequence", "ridge", "cart", "makoto")
                        ),
                        f"{r['methods']['sequence']['change']:+.6f}",
                    ]
                )
    return table(
        [
            "Period",
            "Reports",
            "Days",
            "M5+",
            "Sequence",
            "Ridge",
            "CART",
            "Placement",
            "Δ vs sequence",
        ],
        d,
    )


def part(phase, mode, h, row, profiles):
    methods = row["methods"]
    names = [k for k, v in methods.items() if "bands" in v]
    base = methods["sequence"]
    chosen = methods["makoto"]
    per = [
        f"## {LABEL[phase]} · {mode} · {h} {'day' if h == '1' else 'days'}",
        f"{row['issues']:,} issues, {row['events']:,} reports and {row['occupied']:,} occupied cells in {row['cells']:,} cell forecasts. Assignment covered {int(row['support'][0]):,} cell forecasts and {int(row['support'][2]):,} reports. The busiest region-quarter had {row['busiest']['events']} reports in area {row['busiest']['region']} and bin {row['busiest']['quarter']}.",
        "### Count comparison",
        table(
            [
                "Forecast",
                "Expected",
                "Score",
                "vs Soon",
                "Placement − row",
                "Region × quarter 95%",
                "Two-year 95%",
                "Years ahead of row",
                "Skip busiest",
                "Worst block omission",
            ],
            [
                [
                    k,
                    f"{v['expected']:.2f}",
                    f"{v['score']:.4f}",
                    f"{v['gain']:+.6f}",
                    f"{v['change']:+.6f}",
                    span(v["region"]),
                    span(v["window"]),
                    v["yearsWon"],
                    f"{v['omitBusiest']:+.6f}",
                    (
                        "—"
                        if v["minimumWithoutBlock"] is None
                        else f"{v['minimumWithoutBlock']:+.6f}"
                    ),
                ]
                for k, v in methods.items()
            ],
        ),
        "### Occurrence, ranking and log terms",
        table(
            [
                "Forecast",
                "Expected occupied",
                "Brier × 10⁶",
                "Binary log per occupied",
                "First Δ",
                "Repeat Δ",
                "Missed at 130 / 1,304 / 6,520",
                "Occupied missed at same budgets",
            ],
            [
                [
                    k,
                    f"{v['expectedOccupied']:.2f}",
                    f"{v['brier']:.5f}",
                    f"{v['binary']:.6f}",
                    f"{v['first'] - base['first']:+.3f}",
                    f"{v['repeat'] - base['repeat']:+.3f}",
                    *[
                        " / ".join(str(v[f][i]) for i in ("130", "1304", "6520"))
                        for f in ("misses", "occupiedMisses")
                    ],
                ]
                for k, v in methods.items()
                if k in names
            ],
        ),
        f"Placement saves {base['brierSaved']:+.6f} Brier units per million cell forecasts ({span(base['qBrier'])}) and gains {base['logGain']:+.6f} in binary log score per occupied cell ({span(base['qLog'])}) over sequence.",
        table(
            [
                "Band",
                "Sequence cells",
                "Expected",
                "Observed",
                "Placement cells",
                "Expected",
                "Observed",
            ],
            [
                [
                    label,
                    *[
                        f"{x:,.2f}" if j == 1 else f"{int(x):,}"
                        for v in (base, chosen)
                        for j, x in enumerate(v["bands"][i])
                    ],
                ]
                for i, label in enumerate(
                    [
                        "<10⁻⁶",
                        "10⁻⁶–10⁻⁵",
                        "10⁻⁵–10⁻⁴",
                        "10⁻⁴–0.001",
                        "0.001–0.01",
                        "0.01–0.05",
                        "0.05–0.1",
                        "0.1–0.25",
                        "0.25–0.5",
                        "0.5–1",
                    ]
                )
            ],
        ),
        "### Transfer and omissions",
        table(
            ["Issue year", "Events", "vs sequence", "vs ridge", "vs CART"],
            [
                [
                    year,
                    r["events"],
                    *[
                        f"{r['gains']['makoto'] - r['gains'][k]:+.6f}"
                        for k in ("sequence", "ridge", "cart")
                    ],
                ]
                for year, r in row["years"].items()
            ],
        ),
        table(
            [
                "Population",
                "Cells",
                "Events",
                "Occupied",
                "Sequence mean",
                "Placement mean",
                "First Δ",
                "Repeat Δ",
                "Count gain",
                "Brier saved × 10⁶",
            ],
            [
                [
                    k,
                    int(v["cells"]),
                    int(v["events"]),
                    int(v["occupied"]),
                    f"{v['mean']:.2f}",
                    f"{v['newMean']:.2f}",
                    f"{v['first']:+.2f}",
                    f"{v['repeat']:+.2f}",
                    f"{v['gain'] / v['events']:+.6f}",
                    f"{1e6 * v['brierSaved'] / v['cells']:+.5f}",
                ]
                for k, v in profiles["splits"].items()
            ],
        ),
    ]
    c = profiles["checks"]
    per.append(
        table(
            [
                "Reference",
                "Seed 3",
                "Seed 19",
                "Seed 107",
                "Worst area omission",
                "Worst quarter omission",
            ],
            [
                [
                    k,
                    *[span(c["joint"][seed][i]) for seed in ("3", "19", "107")],
                    f"{c['regionOmission'][i]:+.6f}",
                    f"{c['timeOmission'][i]:+.6f}",
                ]
                for i, k in enumerate(c["against"])
            ],
        )
    )
    return "\n\n".join(per)


def render():
    profile = read("results/profiles")
    clip = read("results/clipping")
    lines = [
        "# Global placement results",
        "Exploratory. The 2026 record is partial. Scores drop the shared log factorial. Count differences are nats per event, positive for the candidate. In tables of differences, the candidate is placement unless the header names another contrast. First and repeat terms are total event log changes versus sequence. They omit the exposure penalty. The all-cell penalty is included in all count scores. Lower Brier loss, higher binary log score and fewer misses are better. Ranges are paired empirical 95% intervals. A single extension block has no whole-block interval.",
        headline(),
        "The rejection tests are in [verdict.json](verdict.json). The [main](replay.json) and [extension](extension.json) ledgers include all annual comparisons, six-block sums where available, every probability band for all seven spatial models and the individual omission and calibration checks. Bands include the lower endpoint. Binary ranges resample worldwide quarters. Placement ridge and CART start from sequence. The prefix sequence-half identifies earlier corrections fitted on activity. For definitions of the upstream controls see the [report](../README.md).",
        "Subsets and seed checks are descriptive. Active cells have a catalog M5+ within 100 km of the center in the previous 30 days. Quiet is the complement. Deep uses the Slab2 footprint at 70 km or deeper. Outside is the part with no assigned report. These subsets overlap. See [profiles.json](profiles.json) for all 412 regional sums in grid order, including empty regions, and quarterly sums. Each row stores events and total gains against sequence, ridge and CART. Time bins are 91.3125 days from the Unix epoch. Resampling seeds vary the draws only.",
        "## Clipping check after evaluation",
        "Pooled over both reporting assumptions. Only multi-center groups with events can change the global count score. Same means every allocation agrees with ridge within 10⁻¹². All gains use every report, including those outside the groups, with sequence as reference. Centering was diagnostic only.",
        table(
            [
                "Block start",
                "Days",
                "Groups",
                "Same",
                "Clipped cells",
                "Eligible cells",
                "Ridge",
                "Placement",
                "Centered",
            ],
            [
                [
                    y,
                    h,
                    v["groups"],
                    v["same"],
                    v["clipped"],
                    v["cells"],
                    *[
                        f"{v[k] / v['events']:+.6f}"
                        for k in ("ridge", "makoto", "centered")
                    ],
                ]
                for p in PHASES
                for h in ORDER
                for y, v in clip[p][h]["blocks"].items()
            ],
        ),
    ]
    for phase in PHASES:
        docs = read("results/" + phase)
        for mode in MODES:
            for h in ORDER:
                lines.append(
                    part(phase, mode, h, docs[h][mode], profile[phase][h][mode])
                )
    return "\n\n".join(lines) + "\n"


if __name__ == "__main__":
    (HERE / "results/summary.md").write_text(render())
