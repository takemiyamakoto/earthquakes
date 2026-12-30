"""Export the paired daily score tables after verifying the transfer checks."""

from check import PERIODS, OUT, read, check_period

LABELS = {
    "Soon": "Soon",
    "ridge": "New ridge",
    "cart": "New CART",
    "mixed": "New Makoto mix",
    "originalRidge": "Earlier ridge",
    "originalCart": "Earlier CART",
    "originalDeep": "Earlier Deep",
    "linear": "Linear transfer",
    "tree": "CART transfer",
    "transfer": "**Makoto transfer**",
    "chainsOnly": "Old chains only",
    "oldTreeOnly": "Old CART only",
    "pairsOnly": "Makoto pairs only",
    "pairTreeOnly": "CART pairs only",
}
TITLES = {
    "replay": "2014–25 replay",
    "extension": "2026 through 21 December",
    "dev": "2004–13 development",
}


def sign(x):
    return f"{x:+.6f}".replace("-", "−")


def band(x):
    return "[" + ", ".join(map(sign, x)) + "]"


def render():
    doc = [
        "# Daily transfer results",
        "All gains are nats per M5+ event. The first table in each period compares every forecast with Soon. The following two compare the single Makoto transfer candidate with each reference directly. A positive paired value favors the candidate. The final column counts two-year fit windows with positive differences, with the partial 2026 interval counted once.",
        "The paired 95% ranges use geographic region by fitting period, then entire fitting periods separately. In 2026 the time range instead resamples seven-day worldwide blocks. The two samples use the same predictions and differ only in resampling unit. Revised and simulated delayed histories share outcomes. [Method names and formulas](../METHODS.md) · [Decision rule](../PLAN.md)",
    ]
    for period in ("replay", "extension", "dev"):
        s = read(period + ".json")
        rows = [read(str(y) + ".json") for y in PERIODS[period]]
        check_period(period, rows)
        doc += [
            f"## {TITLES[period]}",
            f"[Full comparisons]({period}.json) · [Pair decomposition](noise-{period}.json) · {s['revised']['events']:,} events",
            "| Forecast | Revised vs Soon | Delayed vs Soon |\n| --- | ---: | ---: |\n"
            + "\n".join(
                f"| {name} | {sign(s['revised']['gains'][key])} | {sign(s['delayed']['gains'][key])} |"
                for key, name in LABELS.items()
                if key != "Soon"
            ),
        ]
        for mode in ("revised", "delayed"):
            head = [
                "| Compared with | Difference | Geographic range | Time range | Positive |",
                "| --- | ---: | ---: | ---: | ---: |",
            ]
            for k, label in LABELS.items():
                if k == "transfer":
                    continue
                v = s[mode]["transferMinus"][k]
                head.append(
                    f"| {label} | {sign(v['gain'])} | {band(v['geographic'])} | {band(v['time'])} | {v['positiveBlocks']}/{len(rows)} |"
                )
            doc += [f"### {mode.title()} reports", "\n".join(head)]
        head = [
            "| Refit year | Old Deep, dynamic | Old Deep, fixed | Active pair weights, dynamic | Active pair weights, fixed | Revised vs Soon | Delayed vs Soon |",
            "| --- | ---: | ---: | ---: | ---: | ---: | ---: |",
        ]
        for r in rows:
            coeffs = [r["weights"][p]["transfer"] for p in ("dynamic", "fixed")]
            n = [(len(v) - 3) // 2 for v in coeffs]
            vals = (
                [f"[{r['year']}]({r['year']}.json)"]
                + [f"{v[1]:.4f}" for v in coeffs]
                + [
                    f"{sum(a > 0 for a in v[3 : 3 + k])}/{k}"
                    for v, k in zip(coeffs, n, strict=True)
                ]
                + [
                    sign(r[m]["gains"]["transfer"] / r[m]["events"])
                    for m in ("revised", "delayed")
                ]
            )
            head.append("| " + " | ".join(vals) + " |")
        doc += [
            "### What changed after each refit",
            "Old Deep denotes the weight on its earlier nonlinear contribution. The paired counts show how many of the new Makoto feature pairs had a positive weight.",
            "\n".join(head),
        ]
    return "\n\n".join(doc) + "\n"


if __name__ == "__main__":
    report = render()
    path = OUT / "summary.md"
    if path.exists() and path.read_text() != report:
        raise ValueError("Different report")
    if not path.exists():
        with path.open("x") as f:
            f.write(report)
    print(path)
