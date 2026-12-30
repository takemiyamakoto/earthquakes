"""Draw figure.svg from the published results. Needs the standard library only."""

import json
from pathlib import Path

HERE = Path(__file__).resolve().parent
INK, SOFT, GRID, ONE, TWO = "#191919", "#666666", "#e4e4e4", "#257de0", "#f47230"


def read(name):
    return json.loads((HERE / f"results/{name}.json").read_text())


def draw(fifths, replay):
    rows = [
        ("Added to the simple hourly forecast", None),
        ("Depth only", "depth - one law"),
        ("Straight lines", "ridge - one law"),
        ("CART", "cart - one law"),
        ("Makoto Learn", "makoto - one law"),
        ("Added to the best hourly forecast", None),
        ("Makoto Learn", "makoto stack - makoto of the eighth study"),
        ("Lines, then Makoto", "mixed stack - makoto of the eighth study"),
    ]
    top, step, second = 168, 44, 500
    height = second + 34 * len(rows) + 62
    out = [
        f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 900 {height}" role="img" aria-labelledby="t d">',
        '<title id="t">Regional aftershock yields in the hourly forecast</title>',
        '<desc id="d">Above, aftershocks forecast and recorded against one law for every place, in five groups. '
        "Below, what regional yields add to two hourly forecasts.</desc>",
        f'<rect width="900" height="{height}" fill="white"/><g font-family="system-ui,sans-serif">',
    ]

    def text(x, y, s, size=15, fill=INK, weight=400, anchor="start"):
        out.append(f'<text x="{x:.1f}" y="{y:.1f}" font-size="{size}" fill="{fill}" font-weight="{weight}" text-anchor="{anchor}">{s}</text>')

    def rule(x, y, u, v, fill=GRID, width=1.0):
        out.append(f'<path d="M{x:.1f} {y:.1f}L{u:.1f} {v:.1f}" stroke="{fill}" stroke-width="{width}"/>')

    def dot(x, y, fill):
        out.append(f'<circle cx="{x:.1f}" cy="{y:.1f}" r="6" fill="{fill}" stroke="white" stroke-width="2"/>')

    n = round(sum(f["reports"] for f in fifths))
    text(24, 38, "Same-day aftershocks, against one law for every place", 21, INK, 650)
    text(24, 64, f"{n:,} reports, 2014–26, in five groups ranked by Makoto’s yield. Each group has the same count under one law.", 15, SOFT)
    text(24, 85, "Reports arrive an hour late. Every forecast used earlier years only.", 15, SOFT)
    dot(30, 111, ONE)
    text(44, 116, "Recorded", 14)
    dot(130, 111, TWO)
    text(144, 116, "Forecast with Makoto’s yields", 14)
    left, right = 170, 860
    x = lambda v: left + (right - left) * v / 2.25
    for v in (0, 0.5, 1, 1.5, 2):
        rule(x(v), top - 20, x(v), top + step * 5 - 24, "#9c9c9c" if v == 1 else GRID)
        text(x(v), top + step * 5 - 4, f"{v:g}×", 13, SOFT, 400, "middle")
    for i, f in enumerate(fifths):
        y = top + step * i
        seen, said = f["attributed"] / f["one_law"], f["regional"] / f["one_law"]
        text(24, y + 5, ["Lowest fifth", "Second", "Middle", "Fourth", "Highest fifth"][i])
        rule(x(seen), y, x(said), y, "#c4c4c4", 2)
        dot(x(said), y, TWO)
        dot(x(seen), y, ONE)
        side = 1 if seen >= said or seen < 0.25 else -1
        text(max(x(seen), x(said) if seen < 0.25 else 0) + 13 * side, y + 5, f"{seen:.2f}×", 14, INK, 600, "start" if side > 0 else "end")
    text(24, second - 62, "What regional yields add", 21, INK, 650)
    text(24, second - 36, "Nats per M5+ earthquake in 2014–25. Lines hold 95% of resamples. At least 0.005 was asked for in advance.", 15, SOFT)
    left, right = 250, 780
    x = lambda v: left + (right - left) * (v + 0.002) / 0.02
    end = second + 34 * len(rows)
    for v in (0, 0.005, 0.01, 0.015):
        rule(x(v), second + 22, x(v), end - 16, "#9c9c9c" if v in (0, 0.005) else GRID)
        text(x(v), end + 6, f"+{v:g}" if v else "0", 13, SOFT, 400, "middle")
    for i, (name, pair) in enumerate(rows):
        y = second + 34 * i + 6
        if pair is None:
            out.append(f'<rect x="20" y="{y - 14:.1f}" width="860" height="28" fill="white"/>')
            text(24, y + 5, name, 15, INK, 650)
            continue
        q = replay["prompt"]["pairs"][pair]
        lo, hi = q["region_quarter"]
        text(40, y + 5, name)
        rule(x(lo), y, x(hi), y, ONE, 2)
        dot(x(q["gain"]), y, ONE)
        text(876, y + 5, f"{q['gain']:+.4f}", 14, INK, 600, "end")
    text(24, end + 36, "Exploratory: all these years had been studied before. Aftershocks are assigned to reports by the one law’s own shares.", 13, SOFT)
    return "\n".join([*out, "</g></svg>", ""])


if __name__ == "__main__":
    (HERE / "figure.svg").write_text(draw(read("look")["prompt"]["fifths"]["makoto"], read("replay")))
