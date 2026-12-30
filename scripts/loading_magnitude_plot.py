"""Compare changes in deep M2 stress at catalog times and in regional fits."""
from html import escape
import json
import math
from pathlib import Path


def signed(value, places):
    if not round(value, places):
        return f"{0:.{places}f}"
    return f"{value:+,.{places}f}".replace("-", "−")


def figure(report):
    rows, models = (report["chart"][key] for key in ("rows", "models"))
    ink, muted, grid = "#142e43", "#455f76", "#dce5ec"
    blue, purple, teal = "#12629b", "#7941a8", "#006e62"
    first = 232
    divider = first + 42*(len(rows)-1) + 44
    second = divider + 191
    bottom = second + 54*(len(models)-1) + 36
    height = bottom + 105
    svg = [
        f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1080 {height}" role="img" aria-labelledby="title desc">',
        '<title id="title">Earthquake magnitude and the M2 reversal during opposing tides</title>',
        '<desc id="desc">Extra decline in deep lunar M2 stress and mean phase cosine during opposition '
        'after adjusting for the earthquake distribution. The second panel compares regional timing models '
        'with and without a magnitude dependence in the response to effective normal stress.</desc>',
        f'<rect width="1080" height="{height}" fill="white"/>',
        '<g font-family="system-ui,sans-serif" style="font-variant-numeric:tabular-nums">',
    ]

    def label(x, y, text, size=16, color=ink, weight=400, anchor="start"):
        svg.append(f'<text x="{x}" y="{y}" text-anchor="{anchor}" fill="{color}" '
                   f'font-size="{size}" font-weight="{weight}">{escape(str(text))}</text>')

    def line(x1, y1, x2, y2, color=grid, width=1):
        svg.append(f'<path d="M{x1} {y1}L{x2} {y2}" stroke="{color}" stroke-width="{width}"/>')

    def bar(origin, end, y, color):
        line(origin, y, end, y, color, 7)
        svg.append(f'<circle cx="{end}" cy="{y}" r="5" fill="{color}" stroke="white"/>')

    def axis(values, x1, x2, y1, y2, precision):
        """Show zero and the outside ticks. Short axes can have long decimals."""
        lo, hi = min(0., min(values)), max(0., max(values))
        unit = 10**math.floor(math.log10(max((hi-lo)/4, 10**-precision)))
        step = next(unit*k for k in (1, 2, 5, 10) if unit*k >= (hi-lo)/4)
        a, b = math.floor(lo/step), math.ceil(hi/step)
        if a == b:
            a, b = -1, 1
        places = max(0, -math.floor(math.log10(step)))

        def scale(v):
            return round(x1 + (x2-x1)*(v/step-a)/(b-a), 2)

        for i in range(a, b+1):
            x = scale(i*step)
            line(x, y1, x, y2, grid if i else "#7b92a6", 1 if i else 1.8)
            if not i or (i in (a,b) and abs(x-scale(0)) >= 56):
                label(x, y1-10, signed(i*step, places) if i else "0", 14, muted, 500, "middle")
        return scale

    label(26, 41, "Earthquake magnitude and the M2 reversal during opposing tides", 27, ink, 650)
    label(26, 75, "We compared 290 deep earthquakes at eleven locations from 1986 through 2025.", 17, muted)
    label(26, 101, "Positive values show a larger decline from 1986–99 to 2014–25 during opposition than during reinforcement.", 16, muted)
    label(26, 151, "At earthquake times", 19, ink, 620)
    label(431, 151, "Extra M2 decline (Pa)", 17, blue, 640, "middle")
    label(832, 151, "Extra decline in mean cos(phase)", 17, teal, 640, "middle")
    label(26, 190, "Distribution controls", 15, muted, 560)
    top = first-26
    stress = axis([r["pa"] for r in rows], 312, 550, top, divider-20, 1)
    phase = axis([r["projection"] for r in rows], 710, 954, top, divider-20, 3)
    for i, row in enumerate(rows):
        y = first + i*42
        label(26, y+6, row["label"], 16, ink, 550)
        bar(stress(0), stress(row["pa"]), y, blue)
        label(646, y+6, signed(row["pa"], 1), 17, blue, 600, "end")
        bar(phase(0), phase(row["projection"]), y, teal)
        label(1054, y+6, signed(row["projection"], 3), 17, teal, 600, "end")

    line(26, divider, 1054, divider)
    label(26, divider+42, "Does sensitivity to effective normal stress vary with magnitude?", 23, ink, 640)
    label(26, divider+74, "For each region, we fitted both timing models on the other regions. Only the second adds this dependence.", 16, muted)
    label(26, divider+118, "Regional timing fit", 17, ink, 620)
    label(410, divider+118, "Extra M2 decline (Pa)", 17, ink, 620, "middle")
    label(606, divider+118, "Without", 16, blue, 650, "end")
    label(714, divider+118, "With", 16, purple, 650, "end")
    label(906, divider+118, "Timing gain (nats/event)", 17, teal, 640, "middle")
    top = second-32
    model = axis([r[k] for r in models for k in ("base_pa", "added_pa")], 312, 508, top, bottom-10, 1)
    gain = axis([r["gain"] for r in models], 774, 954, top, bottom-10, 4)
    for i, row in enumerate(models):
        y = second + i*54
        if i:
            line(26, y-27, 1054, y-27)
        label(26, y+6, row["label"], 16, ink, 550)
        for key, color, dy, x in (("base_pa", blue, -7, 606), ("added_pa", purple, 7, 714)):
            bar(model(0), model(row[key]), y+dy, color)
            label(x, y+6, signed(row[key], 1), 16, color, 600, "end")
        bar(gain(0), gain(row["gain"]), y, teal)
        label(1054, y+6, signed(row["gain"], 4), 16, teal, 600, "end")

    line(26, bottom, 1054, bottom)
    label(26, bottom+32, "Positive timing gains mean that adding magnitude sensitivity raised the log probability of the earthquake times.", 15, muted)
    label(26, bottom+57, "The phase cosine gives each event unit amplitude. It equals +1 at peak M2 stress and −1 at the trough.", 15, muted)
    label(26, bottom+82, "All stresses are modeled. These exploratory comparisons use previously studied locations and years.", 15, muted)
    return "\n".join(svg+["</g></svg>"])+"\n"


if __name__ == "__main__":
    src = Path(__file__).resolve().parents[1]/"research/loading/magnitude-results.json"
    print(figure(json.loads(src.read_text())), end="")
