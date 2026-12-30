"""Render all main alternatives, counts, probabilities and ranges from compact outputs."""

import json
from pathlib import Path

HERE = Path(__file__).resolve().parent
BASE = HERE / "results"
NAMES = {
    "Soon": "Soon",
    "priorRidge": "Earlier ridge",
    "priorCart": "Earlier CART",
    "priorMix": "Earlier Makoto mix",
    "priorAnchor": "Previous starting rate",
    "oldRidge": "Two-part ridge",
    "oldCart": "Two-part CART",
    "oldMakoto": "Two-part Makoto",
    "blend": "Starting blend",
}
for level in ("half", "full"):
    for key, name in {
        "Ridge": "ridge",
        "Cart": "CART",
        "Makoto": "Makoto",
        "Shared": "Makoto without state",
        "MarkRidge": "ridge conversion",
        "MarkCart": "CART conversion",
        "OldP": "old capped probability",
        "Poisson": "Poisson conversion",
    }.items():
        NAMES[level + key] = level.title() + " · " + name


def read(key):
    return json.loads((BASE / (key + ".json")).read_bytes())


def interval(x):
    return "—" if x is None else f"[{x[0]:+.6f}, {x[1]:+.6f}]"


def render():
    verdict = read("verdict")
    order = verdict["order"]
    chosen = verdict["choice"] + "Makoto"
    assert set(order) == set(NAMES) and len(order) == len(NAMES)
    lines = [
        "# Count and first-event score ledger",
        "",
        "[Main report](../README.md) · [Decision](verdict.json) · [Methods](../settings.md) · [Regional experiment](../adaptive/README.md) · [Smooth control](../calibration/README.md)",
        "",
        "Gains compare count scores against Soon in nats per recorded event, including empty cells. Higher is better. Count score omits the common factorial term. Brier loss is per million cell forecasts. Misses fall outside the top 6,520 cells at each issue. First and extra are total changes in log rate for observed events. The penalty adds Soon’s expected count minus the named forecast’s.",
        "",
        "Paired differences and 95% ranges favor the selected activity model when positive. Whole-window ranges enumerate all ordered resamples of two-year blocks. A single block has no such range. Calibration gains use saved Brier loss and binary log gain per occupied cell. Their paired ranges resample worldwide quarters. Both coverages and sample counts are shared across methods. Do not sum different horizons or reporting scenarios.",
        "",
        "The selected count adjustment has "
        + verdict["choice"]
        + " strength. The eight final probability alternatives use the corresponding Makoto means, preserving the ranking and count scores. The previous two-part Makoto probability is capped by the new mean when transferred. The earlier original is shown separately.",
        "",
    ]

    def table(header, rows):
        lines.append("| " + " | ".join(header) + " |")
        lines.append("| --- |" + " ---: |" * (len(header) - 1))
        for row in rows:
            lines.append("| " + " | ".join(map(str, row)) + " |")
        lines.append("")

    for phase, period in [
        ("replay", "2014–25"),
        ("extension", "Partial 2026"),
        ("dev", "Development 2010–13"),
    ]:
        lines.extend([f"## [{period}]({phase}.json)", ""])
        data = read(phase)
        for h in ("1", "7", "30"):
            for mode in ("revised", "delayed"):
                r = data[h][mode]
                m = r["methods"]
                lines.extend(
                    [
                        f"### {h} day{'s' if h != '1' else ''} · {mode} reports",
                        "",
                        f"{r['issues']:,} issues · {r['cells']:,} cell forecasts · {r['events']:,} events · {r['occupied']:,} occupied · {r['quarters']} quarters",
                        "",
                    ]
                )

                def title(k):
                    return "**" + NAMES[k] + "**" if k == chosen else NAMES[k]

                table(
                    [
                        "Forecast",
                        "Gain",
                        "Raw score",
                        "Expected",
                        "Placement",
                        "Rate",
                        "First",
                        "Extra",
                        "Misses",
                    ],
                    (
                        [
                            title(k),
                            f"{d['gain']:+.6f}",
                            f"{d['score']:.4f}",
                            f"{d['expected']:.2f}",
                            f"{d['placement']:+.6f}",
                            f"{d['rate']:+.6f}",
                            f"{d['first']:+.3f}",
                            f"{d['repeat']:+.3f}",
                            d["misses"],
                        ]
                        for k in order[:17]
                        for d in [m[k]]
                    ),
                )
                table(
                    [
                        "Reference",
                        "Selected minus reference",
                        "Region-quarter",
                        "Whole window",
                        "Years won",
                        "Sectors won",
                    ],
                    (
                        [
                            title(k),
                            f"{d['change']:+.6f}",
                            interval(d["regions"]),
                            interval(d["blocks"]),
                            d["betterYears"],
                            d["betterSectors"],
                        ]
                        for k in order[:17]
                        if k != chosen
                        for d in [m[k]]
                    ),
                )
                table(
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
                            title(k),
                            f"{d['occupied']:.3f}",
                            f"{d['log']:.4f}",
                            f"{d['brier']:.6f}",
                            f"{d['bandError']:.3%}",
                            d["occupiedMisses"],
                        ]
                        for k in order
                        for d in [m[k]]
                    ),
                )
                table(
                    [
                        "Reference",
                        "Brier saved",
                        "Worldwide quarter",
                        "Binary gain",
                        "Worldwide quarter",
                    ],
                    (
                        [
                            title(k),
                            f"{d['brierSaved']:+.6f}",
                            interval(d["qBrier"]),
                            f"{d['logGain']:+.6f}",
                            interval(d["qLog"]),
                        ]
                        for k in order
                        if k != chosen
                        for d in [m[k]]
                    ),
                )
                refs = [
                    "oldMakoto",
                    verdict["choice"] + "Ridge",
                    verdict["choice"] + "Cart",
                ]
                idx = order.index(chosen)
                table(
                    [
                        "Year of issue",
                        "Events",
                        "Gain vs Soon",
                        "vs two-part Makoto",
                        "vs matched ridge",
                        "vs matched CART",
                        "Brier saved vs old Makoto",
                    ],
                    (
                        [
                            yr,
                            d["events"],
                            f"{d['gains'][idx]:+.6f}",
                            *[
                                f"{d['gains'][idx] - d['gains'][order.index(k)]:+.6f}"
                                for k in refs
                            ],
                            f"{d['brier'][order.index('oldMakoto')]:+.6f}",
                        ]
                        for yr, d in r["years"].items()
                    ),
                )
                table(
                    [
                        "Longitude",
                        "Events",
                        "Gain vs Soon",
                        "vs two-part Makoto",
                        "vs matched ridge",
                        "vs matched CART",
                    ],
                    (
                        [
                            f"{90 * i - 180}° to {90 * i - 90}°",
                            int(d[0]),
                            f"{d[1 + idx] / d[0]:+.6f}",
                            *[
                                f"{(d[1 + idx] - d[1 + order.index(k)]) / d[0]:+.6f}"
                                for k in refs
                            ],
                        ]
                        for i, d in enumerate(r["sectors"])
                    ),
                )
                edges = [
                    "0",
                    "0.0001",
                    "0.001",
                    "0.01",
                    "0.1",
                    "1",
                    "5",
                    "10",
                    "25",
                    "50",
                    "100",
                ]
                table(
                    [
                        "Selected chance (%)",
                        "Forecasts",
                        "Mean (%)",
                        "Observed (%)",
                        "Occupied",
                    ],
                    (
                        [
                            edges[i] + "–" + edges[i + 1],
                            int(n),
                            f"{100 * e / n:.7f}" if n else "—",
                            f"{100 * z / n:.7f}" if n else "—",
                            int(z),
                        ]
                        for i, (n, e, z) in enumerate(m[chosen]["bands"])
                    ),
                )
                lines.extend(
                    [
                        f"After omitting the busiest region-quarter, the gain over Soon was {m[chosen]['omit1']:+.6f}. After ten such omissions it was {m[chosen]['omit10']:+.6f}.",
                        "",
                    ]
                )
    return "\n".join(lines)


if __name__ == "__main__":
    (BASE / "summary.md").write_text(render())
