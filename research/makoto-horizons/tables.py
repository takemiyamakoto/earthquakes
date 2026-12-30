"""Human-readable numerical record, generated without access to training data."""

from pathlib import Path
import json

ROOT = Path(__file__).resolve().parent
LABELS = {
    "Soon": "Soon",
    "priorRidge": "Previous ridge",
    "priorCart": "Previous CART",
    "priorMix": "Previous mix",
    "anchor": "Starting rate",
    "separate-ridge": "Two parts · ridge",
    "separate-cart": "Two parts · CART",
    "separate-makoto": "Two parts · Makoto",
    "direct-ridge": "Direct ridge",
    "direct-cart": "Direct CART",
    "direct-makoto": "Direct Makoto",
}
PERIODS = {
    "replay": "2014–25 replay",
    "extension": "2026 through December 21",
    "dev": "2008–13 development",
}


def get(name):
    return json.loads((ROOT / (name + ".json")).read_bytes())


def number(x):
    return f"{x:+.6f}"


def interval(v):
    return "—" if v is None else "[" + ", ".join(number(x) for x in v) + "]"


def render():
    out = [
        "# Full score ledger",
        "",
        "[Report](../README.md) · [Study decision](verdict.json) · [Cross-horizon results](../scale/results/summary.md) · [Time sensitivity](sensitivity.json)",
        "",
        "All count gains use nats per recorded M5+ event. Higher scores and gains are better. Lower Brier, band errors and misses are better. The selected Makoto model has two parts. A positive paired difference favors it over the row. All distributions use the same issues within each comparison. Percentile ranges are paired 95% intervals. A single 2026 window cannot give a whole-window interval.",
        "",
    ]

    def table(names, rows):
        for row in (names, ["---"] + ["---:"] * (len(names) - 1), *rows):
            assert len(row) == len(names)
            out.append("| " + " | ".join(str(a) for a in row) + " |")
        out.append("")

    robust = get("results/sensitivity")
    for phase, name in PERIODS.items():
        out.extend([f"## [{name}]({phase}.json)", ""])
        for mode, records in get("results/" + phase).items():
            for h, r in records.items():
                out.extend(
                    [
                        f"### {mode.title()} · "
                        + ("24 hours" if h == "1" else h + " days"),
                        "",
                        f"{r['issues']:,} issues · {r['cellIssues']:,} cell forecasts · {r['events']:,} events · {r['occupied']:,} occupied",
                        "",
                    ]
                )
                g = r["methods"]
                table(
                    [
                        "Forecast",
                        "Gain over Soon",
                        "Count score",
                        "Expected",
                        "Spatial gain",
                        "Total rate gain",
                        "Omit busiest",
                        "Omit ten",
                    ],
                    [
                        [
                            LABELS[k],
                            number(m["gain"]),
                            f"{m['score']:.3f}",
                            f"{m['expected']:.2f}",
                            *[
                                number(m[t])
                                for t in (
                                    "spatial",
                                    "globalRate",
                                    "withoutLargest",
                                    "withoutTen",
                                )
                            ],
                        ]
                        for k, m in g.items()
                    ],
                )
                table(
                    [
                        "Reference",
                        "Selected minus reference",
                        "Region-quarter",
                        "Whole fit window",
                        "Year",
                    ],
                    [
                        [
                            LABELS[k],
                            number(m["choiceMinus"]),
                            *[
                                interval(m["paired" + v])
                                for v in ("Region", "Window", "Year")
                            ],
                        ]
                        for k, m in g.items()
                        if k != "separate-makoto"
                    ],
                )
                table(
                    [
                        "Forecast",
                        "First log term",
                        "Repeat log term",
                        "Expected occupied",
                        "Log score",
                        "Brier × 10⁶",
                        "Band error",
                        "Misses",
                        "Occupied misses",
                    ],
                    [
                        [
                            LABELS[k],
                            *[
                                f"{m[v]:.2f}"
                                for v in ("first", "repeat", "expectedOccupied", "log")
                            ],
                            f"{m['brier']:.6f}",
                            f"{m['error']:.6f}",
                            m["misses"],
                            m["occupiedMisses"],
                        ]
                        for k, m in g.items()
                    ],
                )
                out.extend(
                    [
                        "First and repeat terms are total log-rate changes from Soon. The shared exposure adjustment is Soon’s expected count minus the model’s. Misses use exactly 6,520 cells per issue.",
                        "",
                    ]
                )
                if phase in robust:
                    c = robust[phase][mode][h]
                    out.extend(
                        [
                            f"Paired sensitivity using {c['quarters']} worldwide quarters. Positive changes favor the selected forecast. Brier improvements are scaled by a million, log gain is per occupied cell. The omission range drops one "
                            + ("year" if phase == "replay" else "issue")
                            + " at a time.",
                            "",
                        ]
                    )
                    table(
                        [
                            "Reference",
                            "Count gain",
                            "Brier improvement",
                            "Bernoulli gain",
                            "Count omission range",
                        ],
                        [
                            [
                                LABELS[k],
                                *[
                                    number(d[v][0]) + " " + interval(d[v][1:])
                                    for v in ("gain", "brier", "log")
                                ],
                                interval(d["omit"]),
                            ]
                            for k, d in c["models"].items()
                        ],
                    )
                regions = [
                    *r["years"].items(),
                    *((f"Sector {i + 1}", m) for i, m in enumerate(r["sectors"])),
                ]
                table(
                    [
                        "Subset",
                        "Events",
                        "Selected vs Soon",
                        "Selected vs ridge",
                        "Selected vs CART",
                    ],
                    [
                        [
                            k,
                            v["events"],
                            number(v["separate-makoto"]),
                            number(v["separate-makoto"] - v["separate-ridge"]),
                            number(v["separate-makoto"] - v["separate-cart"]),
                        ]
                        for k, v in regions
                    ],
                )
                out.extend(
                    [
                        "Sectors span 90° of longitude each, starting at 180° W and moving east. Each linked JSON record includes the original probability bands and fitting-window results.",
                        "",
                    ]
                )
    return "\n".join(out)


if __name__ == "__main__":
    text = render()
    p = ROOT / "results/summary.md"
    if p.exists():
        if p.read_text() != text:
            raise ValueError("Existing summary differs")
    else:
        with p.open("x") as f:
            f.write(text)
