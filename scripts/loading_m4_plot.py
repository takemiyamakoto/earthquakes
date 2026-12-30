"""Plot historical ComCat counts and M2 contrasts from published aggregates."""
from html import escape
import json
import math
from pathlib import Path

if __package__:
    from .loading_clusters_plot import signed
else:
    from loading_clusters_plot import signed


def figure(report):
    eras, rows = (report["chart"][name] for name in ("eras", "rows"))
    ink, muted, grid = "#142e43", "#455f76", "#dce5ec"
    blue, teal, purple = "#12629b", "#006e62", "#7941a8"
    bands = (("low", "M4.0–4.3"), ("high", "M4.4–4.7"), ("large", "M ≥4.8"))
    peak = max(r[key] for r in eras for key, _ in bands)
    divider = 154 + 45*len(eras)
    first = divider + 211
    bottom = first + 46*(len(rows)-1) + 41
    height = bottom + 115
    svg = [
        f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1150 {height}" '
        'role="img" aria-labelledby="title desc">',
        '<title id="title">Small earthquakes, catalog completeness and opposing tides</title>',
        '<desc id="desc">Annual rates of recorded earthquakes in three magnitude bands and '
        'estimated completeness at eleven locations. Below, lunar M2 stress and phase contrasts '
        'after excluding targets with recent neighbors. Lines span the middle 95% of resampled years.</desc>',
        f'<rect width="1150" height="{height}" fill="white"/>',
        '<g font-family="system-ui,sans-serif" style="font-variant-numeric:tabular-nums">',
    ]

    def label(x, y, text, size=16, color=ink, weight=400, anchor="start"):
        svg.append(f'<text x="{x}" y="{y}" text-anchor="{anchor}" fill="{color}" '
                   f'font-size="{size}" font-weight="{weight}">{escape(str(text))}</text>')

    def line(x, y, x2, y2, color=grid, width=1):
        svg.append(f'<path d="M{x} {y}L{x2} {y2}" stroke="{color}" stroke-width="{width}"/>')

    def axis(key, left, right, digits):
        values = [x for r in rows for x in (r[key], *r[key+"_range"])]
        lo, hi = min(0., min(values)), max(0., max(values))
        unit = 10**math.floor(math.log10(max((hi-lo)/4, 10**-digits)))
        step = next(unit*f for f in (1, 2, 5, 10) if unit*f >= (hi-lo)/4)
        a, b = math.floor(lo/step), math.ceil(hi/step)
        if a == b:
            a, b = -1, 1

        def scale(x):
            return round(left + (right-left)*(x/step-a)/(b-a), 2)

        places = max(0, -math.floor(math.log10(step)))
        for j in range(a, b+1):
            x = scale(j*step)
            line(x, first-25, x, bottom-16, grid if j else "#7b92a6", 1 if j else 1.8)
            if not j or (j in (a, b) and abs(x-scale(0)) >= 54):
                label(x, first-36, signed(j*step, places) if j else "0", 14, muted, 500, "middle")
        return scale

    label(26, 41, "Small earthquakes, catalog completeness and opposing tides", 28, ink, 650)
    label(26, 76, "ComCat events per year across eleven locations, at depths over 70 km through 150 km.", 17, muted)
    label(26, 116, "Period", 16, muted, 580)
    for j, (_, title) in enumerate(bands):
        left = 156 + 245*j
        label(left+100, 116, title, 17, purple, 650, "middle")
        line(left, 132, left, divider-20, "#98aaba")
    label(1012, 116, "Completeness estimate", 16, muted, 580, "middle")
    for i, era in enumerate(eras):
        y = 154 + 45*i
        label(26, y+6, era["era"], 17, ink, 580)
        for j, (key, _) in enumerate(bands):
            value = era[key]
            left = 156 + 245*j
            width = round(143*value/peak, 2) if peak else 0
            line(left, y, left+width, y, purple, 10)
            label(left+208, y+6, f"{value:,.1f}", 16, purple, 620, "end")
        estimate = "—" if era["mc"] is None else f'M{era["mc"]:.1f}'
        label(1012, y+6, estimate, 17, ink, 600, "middle")

    line(26, divider, 1124, divider)
    label(26, divider+34, "The completeness estimate gives the approximate magnitude above which reporting is more consistent.", 16, muted)
    label(26, divider+80, "Does the M2 reversal change when we exclude targets with recent neighbors?", 23, ink, 640)
    label(26, divider+110, "Each screen drops targets with an earlier earthquake within 7 days, 50 km horizontally and 25 km in depth.", 16, muted)
    label(26, first-36, "Screen", 15, muted, 580)
    label(356, first-36, "Targets", 15, muted, 580, "end")
    label(525, first-68, "Extra M2 decline (Pa)", 18, blue, 640, "middle")
    label(920, first-68, "Extra decline in mean cos(phase)", 18, teal, 640, "middle")
    axes = [("pa", axis("pa", 414, 638, 1), blue, 1, 740),
            ("projection", axis("projection", 808, 1032, 3), teal, 3, 1124)]
    for i, row in enumerate(rows):
        y = first + 46*i
        label(26, y+6, row["label"], 16, ink, 550)
        label(356, y+6, row["n"], 16, muted, 520, "end")
        for key, scale, color, digits, right in axes:
            lo, hi = row[key+"_range"]
            line(scale(lo), y, scale(hi), y, color, 2.5)
            for x in (scale(lo), scale(hi)):
                line(x, y-5, x, y+5, color, 2)
            svg.append(f'<circle cx="{scale(row[key])}" cy="{y}" r="6" '
                       f'fill="{color}" stroke="white" stroke-width="1.4"/>')
            label(right, y+6, signed(row[key], digits), 17, color, 630, "end")

    line(26, bottom, 1124, bottom)
    label(26, bottom+30, "Positive values mean a larger decline from 1990–99 to 2014–25 during opposition than during reinforcement.", 16, muted)
    label(26, bottom+59, "The cosine gives each event unit amplitude. It equals +1 at the local M2 stress peak and −1 at the trough.", 16, muted)
    label(26, bottom+88, "Lines span the middle 95% of estimates after resampling whole years. Tidal stresses are modeled.", 16, muted)
    return "\n".join(svg+["</g></svg>"])+"\n"


if __name__ == "__main__":
    src = Path(__file__).resolve().parents[1]/"research/loading/m4-results.json"
    print(figure(json.loads(src.read_text())), end="")
