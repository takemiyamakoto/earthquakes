"""Readable comparisons, deterministically rendered from the locked-choice replays."""

import json
from pathlib import Path

ROOT = Path(__file__).resolve().parent
OUT = ROOT / "results"
PHASES = {
    "replay": "2014–25",
    "extension": "2026 to December 21",
    "dev": "2004–13 development",
}
NAMES = dict(
    ridge="Ridge",
    cart="CART",
    selected="Makoto mix",
    oldRidge="Earlier ridge",
    oldCart="Earlier CART",
    oldDeep="Earlier Deep",
    deep="Deep pairs",
    relu="ReLU pairs",
    geometry="Geometry pairs",
    mixed="Makoto mix",
    original="Mix at old conversion",
    Soon="Soon",
)


def read(name):
    return json.loads((OUT / (name + ".json")).read_text())


def interval(a):
    return "—" if a is None else f"[{a[0]:+.6f}, {a[1]:+.6f}]"


def change(a):
    return f"{a[0]:+.6f} {interval(a[1:])}"


def render():
    lines = [
        "# Full forecast comparison",
        "",
        "[Study](../README.md) · [Fixed tests](../PLAN.md) · [Verdict](verdict.json) · [Interactive view](../index.html)",
        "",
        "All count gains use nats per M5+ event. A positive gain favors the named model over Soon. "
        "A positive difference favors the selected Makoto mix over that row. Brackets give paired 95% resampling ranges. "
        "The 2026 extension has only one fitting window. No annual or whole-window range is available there.",
        "",
        "Both scenarios score the same events. Delays change only the extra correction. "
        "Years were used in earlier studies. None of these comparisons is prospective.",
        "",
    ]

    def table(head, rows):
        for row in [head, ["---"] + ["---:"] * (len(head) - 1), *rows]:
            assert len(row) == len(head)
            lines.append("| " + " | ".join(map(str, row)) + " |")
        lines.append("")

    for phase, label in PHASES.items():
        records = read(phase)
        lines.extend([f"## [{label}]({phase}.json)", ""])
        for name, by_h in records.items():
            lines.extend(["### " + name.capitalize(), ""])
            for h, p in by_h.items():
                methods = p["methods"]
                lines.extend(
                    [
                        f"#### {h} days" if h != "1" else "#### 24 hours",
                        "",
                        f"{p['issues']:,} issues · {p['cellIssues']:,} cell forecasts · {p['events']:,} events · {p['occupied']:,} occupied · Soon expected {p['expectedSoon']:,.1f}",
                        "",
                    ]
                )
                table(
                    [
                        "Model",
                        "Gain",
                        "Region-quarter range",
                        "Mix minus row",
                        "Paired region-quarter",
                        "Paired window",
                        "Expected",
                    ],
                    [
                        [
                            NAMES[k],
                            f"{m['gain']:+.6f}",
                            interval(m["regionRange"]),
                            f"{m['selectedMinus']:+.6f}",
                            interval(m["pairedRange"]),
                            interval(m["pairedWindow"]),
                            f"{m['expected']:,.2f}",
                        ]
                        for k, m in methods.items()
                    ],
                )
                table(
                    ["Fit", "Dynamic", "Fixed", "Gain"],
                    [
                        [
                            NAMES[k],
                            *[f"{v[k2]:+.6f}" for k2 in ("dynamic", "fixed", "gain")],
                        ]
                        for k, v in p["variants"].items()
                    ],
                )
                m = methods["selected"]
                lines.extend(
                    [
                        f"Mix gain after dropping the busiest region-quarter {m['withoutLargest']:+.6f}, after dropping ten {m['withoutTen']:+.6f}. "
                        f"Total log-rate terms for the first event {m['firstLog']:+.3f} and repeats {m['repeatLog']:+.3f}. "
                        f"The expected-count term adds {p['expectedSoon'] - m['expected']:+.3f} nats.",
                        "",
                    ]
                )
                table(
                    [
                        "Conversion",
                        "Brier × 10⁶",
                        "Log score",
                        "Band error",
                        "Expected occupied",
                        "Originally ≥50%",
                        "Mean now",
                        "Observed",
                    ],
                    [
                        [
                            NAMES[k],
                            f"{b['brier']:.6f}",
                            f"{b['log']:.3f}",
                            f"{b['error']:.6f}",
                            f"{b['expectedOccupied']:.1f}",
                            int(n),
                            f"{a / n:.2%}" if n else "—",
                            f"{y / n:.2%}" if n else "—",
                        ]
                        for k, b in p["probabilities"].items()
                        for n, a, y, _ in [b["originalHigh"]]
                    ],
                )
                lines.extend(
                    [
                        "The high group uses each model’s own original probabilities. The two mix rows use exactly the same cells. Each change below favors the calibrated mix when positive. Ranges resample whole quarters. Log changes are per occupied cell.",
                        "",
                    ]
                )
                table(
                    [
                        "Reference",
                        "Brier reduction × 10⁶",
                        "Log gain",
                        "Band error reduction",
                    ],
                    [
                        [NAMES[k], *[change(v[m]) for m in ("brier", "log", "error")]]
                        for k, v in p["changes"].items()
                    ],
                )
                if h != "1":
                    continue
                lines.extend(
                    [
                        "Annual and longitudinal differences use the mix minus each reference. Sectors start at 180° W and run east in 90° steps.",
                        "",
                    ]
                )
                table(
                    ["Subset", "Events", "Soon", "Ridge", "CART", "Earlier Deep"],
                    [
                        [
                            k,
                            row["n"],
                            f"{row['selected']:+.6f}",
                            *[
                                f"{row['selected'] - row[m]:+.6f}"
                                for m in ("ridge", "cart", "oldDeep")
                            ],
                        ]
                        for k, row in [
                            *p["years"].items(),
                            *(
                                (f"Sector {j + 1}", t)
                                for j, t in enumerate(p["sectors"])
                            ),
                        ]
                    ],
                )
                table(
                    ["Start", "Previous factor", "Group rate a", "Dispersion k"],
                    [
                        [yr, f"{d['q']:.6f}", *[f"{v:.6f}" for v in d["parameters"][2]]]
                        for yr, d in p["curves"].items()
                    ],
                )
    lines.extend(
        [
            "All ten bands, annual and sector values, fitting windows and conversion parameters are in each linked data file. The [transfer experiment](../transfer/README.md) has a separate daily comparison.",
            "",
        ]
    )
    return "\n".join(lines)


if __name__ == "__main__":
    data = render()
    path = OUT / "summary.md"
    if path.exists() and path.read_text() != data:
        raise ValueError("Existing summary differs")
    if not path.exists():
        with path.open("x") as out:
            out.write(data)
