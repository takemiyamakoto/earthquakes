"""Tabulate all prospective-like historical predictions and loss diagnostics."""

from study import OUT, read, put, H
from statistics import stdev
import math


def pct(x):
    return f"{x * 100:,.3f}%"


def s(x):
    return f"{x:+.6f}".replace("-", "−")


def pair(r, key="gain", limits="range"):
    a, b = r[limits]
    return f"{s(r[key])} [{s(a)}, {s(b)}]"


def table(head, rows):
    return (
        "\n".join(
            ("| " + " | ".join(map(str, row)) + " |")
            for row in [head, [":---"] + ["---:" for _ in head[1:]], *rows]
        )
        + "\n"
    )


def main():
    v = read(OUT / "verdict.json")
    key = v["chosen"]
    doc = [
        "# Forecast comparison tables",
        "All results are exploratory. The sole selected design is **"
        + key
        + "**. The primary unit is nats per recorded M5+ event, positive for improvement over Soon. Each paired 95% range resamples geography and quarter jointly. [Methods and terms](../METHODS.md) · [Locked choice](choice.json) · [Decision](verdict.json)",
        "The local variants hold the regional count fixed inside the recent-report gate. A and B each use one partition. The last three rows keep only one population's change or use the delayed recent reports. All rows use the global event count at that horizon. The delayed scenario leaves Soon fixed.",
    ]
    diagnostics = {}
    for phase, title in [
        ("replay", "2014–25 replay"),
        ("extension", "2026 through 21 December"),
        ("dev", "2004–13 development"),
    ]:
        d = {h: read(OUT / f"scores-{phase}-{h}.json") for h in H}
        doc.append("## " + title)
        head = ["Forecast", "24 hours", "7 days", "30 days"]
        keys = [
            k + suffix
            for suffix in ["", "-local"]
            for k in (
                "ridge",
                "cart",
                "tree",
                "geometry",
                "deep",
                "geometry-a",
                "geometry-b",
                "deep-a",
                "deep-b",
            )
        ] + [key + k for k in ("-background-only", "-active-only", "-delayed")]
        doc.append(
            table(
                head,
                [
                    [("**" + k + "**" if k == key else k)]
                    + [pair(d[h]["gains"][k]) for h in H]
                    for k in keys
                ],
            )
        )
        doc.append("### Selected method minus the alternatives")
        doc.append(
            table(
                ["Alternative", *head[1:]],
                [
                    [k]
                    + [pair(d[h]["gains"][k], "chosenMinus", "pairedRange") for h in H]
                    for k in ["ridge", "cart", "tree", "geometry", "deep-local"]
                ],
            )
        )
        doc.append("### Counts and occurrence")
        doc.append(
            table(
                [
                    "Days",
                    "Method",
                    "Events",
                    "Expected",
                    "Score",
                    "Brier × 10⁶",
                    "Band error",
                    "Misses at 5%",
                ],
                [
                    [
                        h,
                        "Soon" if k == "Soon" else "Deep",
                        m["counts"]["events"],
                        f"{m['counts']['expected']:.2f}",
                        f"{m['score']:.2f}",
                        f"{1e6 * m['brier']:.4f}",
                        f"{m['calibration']:.5f}",
                        m["miss"],
                    ]
                    for h in H
                    for k in ["Soon", "forecast"]
                    for m in [d[h][k]]
                ],
            )
        )
        doc.append("### Individual years")
        doc.append(
            table(
                ["Issue year", *head[1:]],
                [[k] + [s(d[h]["years"][k][key]) for h in H] for k in d[1]["years"]],
            )
        )
        doc.append("### Robustness")
        stats = []
        for h in H:
            g = d[h]["gains"][key]
            loc = [a[key] for a in d[h]["sectors"]]
            stats.append(
                [h, s(g["withoutLargest"]), s(g["withoutTopTen"]), *map(s, loc)]
            )
        doc.append(
            table(
                [
                    "Days",
                    "Omit largest",
                    "Omit top ten",
                    "180–90° W",
                    "90–0° W",
                    "0–90° E",
                    "90–180° E",
                ],
                stats,
            )
        )
        doc.append(
            "Omissions remove the busiest geographic quarters from the scores. See the full outputs for event counts, observed and expected occurrence by band and paired intervals. "
            + " · ".join(
                f"[{h} day{'s' if h != 1 else ''}](scores-{phase}-{h}.json)" for h in H
            )
        )
        if phase == "replay":
            doc.append("### Annual stability of the daily gain")
            daily = d[1]
            controls = ["Soon", "ridge", "cart"]
            vals = {}
            for name in controls:
                a = [
                    b[key] - (0 if name == "Soon" else b[name])
                    for b in daily["years"].values()
                ]
                leave = []
                for y, b in daily["years"].items():
                    n = sum(
                        r["events"] for year, r in daily["years"].items() if year != y
                    )
                    leave.append(
                        sum(
                            r["events"] * (r[key] - (0 if name == "Soon" else r[name]))
                            for year, r in daily["years"].items()
                            if year != y
                        )
                        / n
                    )
                vals[name] = dict(
                    positive=sum(v > 0 for v in a),
                    sd=stdev(a),
                    leaveOneYear=[min(leave), max(leave)],
                    n=12,
                )
            diagnostics["annual"] = vals
            doc.append(
                table(
                    [
                        "Reference",
                        "Positive years",
                        "Annual SD",
                        "Min without one year",
                        "Max without one year",
                    ],
                    [
                        [k, v["positive"], s(v["sd"]), *map(s, v["leaveOneYear"])]
                        for k, v in vals.items()
                    ],
                )
            )
            doc.append(
                "The annual standard deviation is unweighted. Leave-one-year values omit one issue year from the final score. They retain the past history and fitted model for every remaining issue."
            )
            for h in H:
                b = d[h]["Soon"]["counts"]
                a = d[h]["forecast"]["counts"]
                delta = dict(
                    first=a["first_log"] - b["first_log"],
                    repeat=a["repeat_log"] - b["repeat_log"],
                    expected=a["expected"] - b["expected"],
                )
                assert math.isclose(
                    delta["first"] + delta["repeat"] - delta["expected"],
                    d[h]["gains"][key]["gain"] * a["events"],
                    abs_tol=1e-4,
                )
                diagnostics[str(h)] = delta
            doc.append("### Score decomposition in total nats")
            doc.append(
                table(
                    [
                        "Days",
                        "First log",
                        "Repeat log",
                        "Expected count change",
                        "Net score gain",
                    ],
                    [
                        [
                            h,
                            *[f"{v:.3f}" for v in row.values()],
                            f"{row['first'] + row['repeat'] - row['expected']:.3f}",
                        ]
                        for h in H
                        for row in [diagnostics[str(h)]]
                    ],
                )
            )
            doc.append(
                "First and repeat terms split the event log rate. Subtract the change in the shared exposure penalty to obtain the net gain."
            )
    put(OUT / "stability.json", diagnostics)
    (OUT / "summary.md").write_text("\n\n".join(doc) + "\n")


if __name__ == "__main__":
    main()
