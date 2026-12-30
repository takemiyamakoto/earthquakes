"""Rebuild the paired score and area tables in the portable report."""


def sign(x):
    return f"{x:+.6f}".replace("-", "−")


def render(summaries):
    titles = {"dev": "2012–13", "replay": "2014–25", "extension": "Partial 2026"}
    names = dict(
        Soon="Soon",
        oldMakoto="Two-part",
        halfMakoto="Fifth",
        anchor="Anchor",
        binaryRidge="Binary ridge",
        binaryCart="Binary CART",
        binaryMakoto="Binary Makoto",
    )
    lines = [
        "# Binary occupancy comparisons",
        "",
        "[Summary and method](README.md) · [Plan](PLAN.md)",
        "",
        "Positive changes favor binary Makoto. Brier changes are per million",
        "cell forecasts, log gains are nats per occupied cell. The main",
        "period shows 95% ranges for paired two-year resamples. The JSON",
        "also contains calendar-year ranges and 22 further old controls.",
        "Binary learner comparisons hold inputs and anchor fixed.",
        "",
    ]
    for phase, t in summaries.items():
        lines.extend(["## " + titles[phase], ""])
        for h, row in t.items():
            lines.extend(
                [
                    f"### {h} days",
                    "",
                    f"{row['issues']:,} issues, {row['occupied']:,} occupied cell forecasts and {row['events']:,} reported events.",
                    "",
                    "| Reports | Against | Brier | Log | Brier years won |",
                    "| --- | --- | ---: | ---: | ---: |",
                ]
            )
            for mode in ("revised", "delayed"):
                for k, m in names.items():
                    if k == "binaryMakoto":
                        continue
                    p = row[mode]["paired"][k]
                    scores = []
                    for i, v in enumerate(p["gain"]):
                        interval = (
                            " [" + ", ".join(map(sign, p["block"][i])) + "]"
                            if phase == "replay"
                            else ""
                        )
                        scores.append(sign(v) + interval)
                    lines.append(
                        f"| {mode} | {m} | {scores[0]} | {scores[1]} | {p['wins'][0]} |"
                    )
            lines.extend(
                [
                    "",
                    "Capture counts use the highest 6,520 probabilities per issue.",
                    "At least 50% includes every chance at or above that threshold.",
                    "The last column uses fixed membership in the original two-part",
                    "model’s group at or above 50%.",
                    "",
                    "| Reports | Model | Occupied hits | Events hit | ≥50% observed | Mean chance | Fixed mean |",
                    "| --- | --- | ---: | ---: | ---: | ---: | ---: |",
                ]
            )
            for mode in ("revised", "delayed"):
                data = row[mode]["models"]
                fixed = data["oldMakoto"]["high"][1][0]
                for k, m in names.items():
                    v = data[k]
                    n, p, z = v["high"][1]
                    mean = f"{100 * p / n:.2f}%" if n else "—"
                    orig = f"{100 * v['fixedHigh'] / fixed:.2f}%" if fixed else "—"
                    lines.append(
                        f"| {mode} | {m} | {v['occupiedHits']:,} | {v['eventHits']:,} | {int(z)}/{int(n)} | {mean} | {orig} |"
                    )
            lines.append("")
    return "\n".join(lines)
