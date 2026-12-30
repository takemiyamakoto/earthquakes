"""Rebuild the comparison sheets and paired dot plot from scored forecast files."""

from html import escape
from math import ceil
from decision import RESULTS, read, save, HORIZONS, PERIODS

DISPLAY = {
    "steady": "Steady",
    "candidate": "New fit",
    "flat": "Linear Outlook",
    "delayed": "Delayed inputs",
    "history": "History",
    "physical": "History + physical",
    "ridge": "Ridge + physical",
    "ridge-history": "Ridge, history",
    "affine": "Makoto affine + physical",
    "affine-history": "Makoto affine, history",
    "boost": "Boost + physical",
    "boost-history": "Boost, history",
    "no-detection": "Drop record proxies",
    "no-ocean": "Drop water",
    "no-transfer": "Drop delayed load",
    "clock": "Shift clock",
    "shuffle-tides": "Shuffle tides",
    "shuffle-history": "Shuffle history",
    "history-1731": "History, seed 1731",
    "history-2731": "History, seed 2731",
    "physical-1731": "Physical, seed 1731",
    "physical-2731": "Physical, seed 2731",
}
PANEL = [k for k in DISPLAY if k not in ["steady", "candidate", "flat", "delayed"]]
ORDER = ["steady", "ETAS", "flat", "Outlook", "Next", "Soon", "candidate", "delayed"]


def title(name):
    return DISPLAY.get(name, name)


def sign(v):
    return "—" if v is None else f"{v:+.5f}".replace("-", "−")


def bounds(v):
    return " to ".join(map(sign, v))


def reconciliation():
    out = []
    for period, (a, b) in PERIODS.items():
        for h in HORIZONS:
            doc = [read(f"checks/{y}-{h}.json") for y in range(a, b + 1, 2)]
            n = sum(t["events"] for t in doc)
            for which in ["onStoredFeatures", "reconstructed"]:
                for key in doc[0][which]:
                    seq = [t[which][key] for t in doc]
                    worst = max(seq, key=lambda p: p["max_log"])
                    out.append(
                        dict(
                            period=period,
                            h=h,
                            n=n,
                            method=key,
                            stage=which,
                            sampledDifference=sum(x["hit_term"] - x["extra_expected"] for x in seq)
                            / n,
                            rows=sum(t["rows"] for t in doc),
                            above1e5=sum(x["above_1e_5"] for x in seq),
                            worst=worst["max_log"],
                            utcDay=worst["worst_day"],
                            cell=worst["worst_cell"],
                        )
                    )
    save("reconciliation.json", out)
    return out


def plot(replay, winner):
    w, h = 1140, 870
    svg = [
        f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {w} {h}" role="img" aria-labelledby="name desc">',
        '<title id="name">Paired score gains over Soon, 2014–2025</title>',
        '<desc id="desc">The three panels share a horizontal scale. Yellow denotes the chosen model, blue the other fits. See summary.md for numerical ranges.</desc>',
        '<rect width="100%" height="100%" fill="#09141e"/>',
    ]
    bg = "#283e50"
    muted = "#acc3ce"
    white = "#f2f7fa"
    gold = "#ffbf83"
    blue = "#89d4ec"

    def text(x, y, s, color=white, sz=14, anchor="start"):
        svg.append(
            f'<text x="{x}" y="{y}" fill="{color}" font-size="{sz}" font-family="system-ui, sans-serif" text-anchor="{anchor}">{escape(s)}</text>'
        )

    def line(x1, y1, x2, y2, c=bg, lw=1):
        svg.append(f'<path d="M{x1:.1f},{y1}L{x2:.1f},{y2}" stroke="{c}" stroke-width="{lw}"/>')

    mx = max(
        abs(a) for s in replay for v in s["trials"].values() for a in v["interval"] + [v["gain"]]
    )
    lim = ceil(mx * 1000) / 1000
    text(32, 46, "Which corrections improved on Soon?", white, 28)
    text(
        32,
        77,
        "Exploratory replay  ·  2014–2025  ·  nats per M5+ event  ·  paired 95% block ranges",
        muted,
        16,
    )
    for i, name in enumerate(PANEL):
        y = 177 + 35 * i
        if i in (2, 8, 14):
            line(32, y - 18, 1108, y - 18)
        text(32, y + 5, title(name), gold if name == winner else white, 15)
    for j, s in enumerate(replay):
        x = 388 + 295 * j
        text(x, 116, ["24 hours", "7 days", "30 days"][j], white, 17, "middle")
        for t in [-1, 0, 1]:
            a = x + t * 119
            text(a, 142, sign(t * lim)[:-2] if t else "0", muted, 12, "middle")
            line(a, 152, a, 793, muted if t == 0 else bg)
        for i, name in enumerate(PANEL):
            v = s["trials"][name]
            y = 177 + 35 * i
            a, b = [x + 119 * z / lim for z in v["interval"]]
            c = gold if name == winner else blue
            line(a, y, b, y, c, 2)
            svg.append(f'<circle cx="{x + 119 * v["gain"] / lim:.2f}" cy="{y}" r="5" fill="{c}"/>')
    text(
        32,
        838,
        "Right of zero favors the correction. The locked design is highlighted. All methods include empty cells.",
        muted,
        16,
    )
    (RESULTS / "forecast.svg").write_text("\n".join(svg + ["</svg>", ""]))


def main():
    lines = [
        "# Forecast tables",
        "",
        "All comparisons are exploratory. See [methods](../METHODS.md) for targets, denominators, approximations and missing records. A positive gain favors the first method. Ranges use 2,000 paired block draws.",
        "",
        "![Three panels of changes against Soon](forecast.svg)",
        "",
    ]

    def table(head, rows):
        lines.append("| " + " | ".join(head) + " |")
        lines.append("| :--- |" + " ---: |" * (len(head) - 1))
        for row in rows:
            lines.append("| " + " | ".join(map(str, row)) + " |")
        lines.append("")

    choice = read("choice.json")["chosen"]
    replay = [read(f"scores-replay-{h}.json") for h in HORIZONS]
    assert set(PANEL) == set(replay[0]["trials"])
    plot(replay, choice)
    lines += [
        "## All variants against Soon",
        "",
        "Gains are nats per event. The three seed results for each design use the same outcomes. History omits all physical features. The record, water, transfer and tide controls use the physical design. Only the 2004–13 daily contrast between history and physical entered selection.",
        "",
    ]
    table(
        ["Design", "24 h", "7 days", "30 days"],
        [[title(key), *[sign(s["trials"][key]["gain"]) for s in replay]] for key in PANEL],
    )
    lines += [
        "## Daily learner comparisons",
        "",
        "The last two columns compare the locked fit directly with each alternative. The third column compares each row with Soon. The Brier denominator is every cell-issue.",
        "",
    ]
    table(
        ["Alternative", "Brier", "95% vs Soon", "Locked minus row", "Paired 95%"],
        [
            [
                title(k),
                f"{v['brier']:.9g}",
                bounds(v["interval"]),
                sign(v["candidateOver"]),
                bounds(v["candidateOverRange"]),
            ]
            for k in PANEL
            for v in [replay[0]["trials"][k]]
        ],
    )
    for phase in ["replay", "extension", "dev", "warmup"]:
        label = dict(
            warmup="2000–03 warmup",
            dev="2004–13 development",
            replay="2014–25 replay",
            extension="2026 through 21 December",
        )[phase]
        lines += ["## " + label, ""]
        for h in HORIZONS:
            s = read(f"scores-{phase}-{h}.json")
            m = s["models"]
            n = m["Soon"]["counts"]
            lines += [
                f"### [{h} day{'s' if h > 1 else ''}](scores-{phase}-{h}.json)",
                "",
                f"{s['issues']:,} issues, {n['cells']:,} cell-issues, {n['events']:,} M5+ events and {n['events'] - n['repeats']:,} occupied cells. The history gate covered {s['supportCells']:,} cell-issues with {s['supportEvents']:,} events.",
                "",
            ]
            table(
                [
                    "Forecast",
                    "Expected",
                    "Raw score",
                    "Brier",
                    "Poisson Brier",
                    "Band error",
                    "Top 5% hit",
                    "Misses",
                ],
                [
                    [
                        title(k),
                        f"{t['counts']['expected']:.2f}",
                        f"{t['score']:.2f}",
                        f"{t['brier']:.8g}",
                        f"{t['brierPoisson']:.8g}",
                        f"{t['calibration']:.4f}",
                        f"{t['hitRate']:.2%}",
                        t["miss"],
                    ]
                    for k in ORDER
                    if k in m
                    for t in [m[k]]
                ],
            )
            table(
                [
                    "Compared",
                    "Gain",
                    "Paired 95%",
                    "Without largest",
                    "First log only",
                    "Repeat log only",
                ],
                [
                    [
                        " vs ".join(map(title, k.split(" over "))),
                        sign(v["gain"]),
                        bounds(v["interval"]),
                        sign(v["withoutLargest"]),
                        sign(v["eventLogFirst"]),
                        sign(v["eventLogRepeat"]),
                    ]
                    for k, v in s["pairs"].items()
                ],
            )
            if phase in ("replay", "extension"):
                groups = (
                    list(s["groups"].items())
                    + list(
                        zip(
                            ["180°W–90°W", "90°W–0°", "0°–90°E", "90°E–180°E"],
                            s["longitudeQuadrants"],
                        )
                    )
                    + list(s["years"].items())
                )
                lines += [
                    "Subsets can overlap. The first and repeat columns above split event log terms only. The scores below include empty exposure.",
                    "",
                ]
                table(
                    ["Subset", "Events", "Cell-issues", "Locked vs Soon", "Outlook vs ETAS"],
                    [
                        [
                            k,
                            g["events"],
                            f"{g['cells']:,}",
                            sign(g["candidate"]["overSoon"]),
                            sign(
                                (g["Outlook"]["score"] - g["ETAS"]["score"]) / g["events"]
                                if g["events"]
                                else None
                            ),
                        ]
                        for k, g in groups
                    ],
                )
    checks = reconciliation()
    lines += [
        "## Does the implementation reproduce the archive?",
        "",
        "On the six-control draw, before applying the rolling level. A row here measures the difference between two implementations of one forecast. The prior study used a different trigger threshold for its ETAS reference. The full-grid Next reconstruction uses the newer sequence routines. [All periods, worst cells, and the forest-only checks](reconciliation.json).",
        "",
    ]
    table(
        ["Days", "Model", "Rows", "Change per event", "Max absolute log ratio"],
        [
            [r["h"], r["method"], r["rows"], f"{r['sampledDifference']:+.3g}", f"{r['worst']:.3g}"]
            for r in checks
            if r["period"] == "replay" and r["stage"] == "reconstructed"
        ],
    )
    (RESULTS / "summary.md").write_text("\n".join(lines))


if __name__ == "__main__":
    main()
