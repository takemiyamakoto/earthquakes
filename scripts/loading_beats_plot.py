"""Draw the spring–neap split and gap changes from the eleven-cell study."""
from html import escape
import json
import math
from pathlib import Path


def signed(v, decimals=0):
    if not round(v, decimals):
        return "0"
    return f"{v:+,.{decimals}f}".replace("-", "−")


def figure(report):
    deep = report["split"]["deep"]
    changes = report["chart"]
    ink, muted, pale = "#142e43", "#455f76", "#dde6ed"
    catalog, physics = "#047465", "#b35416"
    blue, purple = "#12629b", "#7941a8"
    svg = [
        '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1040 962" role="img" aria-labelledby="title desc">',
        '<title id="title">The M2 stress reversal and the spring–neap cycle at eleven locations</title>',
        '<desc id="desc">Deep earthquake counts and mean M2 excess stress by era, split by the '
        'relative phases of the local M2 and S2 stresses. The second chart compares the change '
        'in the deep minus shallow M2 gap at event times with five model estimates.</desc>',
        '<rect width="1040" height="962" fill="white"/>',
        '<g font-family="system-ui, sans-serif" style="font-variant-numeric:tabular-nums">',
    ]

    def label(x, y, value, size=16, color=ink, weight=400, anchor="start"):
        svg.append(f'<text x="{x}" y="{y}" text-anchor="{anchor}" fill="{color}" '
                   f'font-size="{size}" font-weight="{weight}">{escape(value)}</text>')

    def rule(y):
        svg.append(f'<path d="M25 {y}H1015" stroke="{pale}"/>')

    def scale(values, y, bottom):
        # Include the zero line and a complete tick beyond it on each side.
        lo, hi = min(0, min(values)), max(0, max(values))
        rough = (hi-lo)/4
        unit = 10**math.floor(math.log10(max(rough, 1)))
        step = min(j*unit for j in (1, 2, 3, 4, 5, 8, 10) if j*unit >= rough)
        first, last = min(-1, math.floor(lo/step)), max(1, math.ceil(hi/step))

        def x_at(v):
            return round(387+475*(v/step-first)/(last-first), 2)

        for i in range(first, last+1):
            x = x_at(i*step)
            label(x, y, signed(i*step), 14, muted, 500, "middle")
            color, width = (pale, 1) if i else ("#849aaa", 1.8)
            svg.append(f'<path d="M{x} {y+12}V{bottom}" stroke="{color}" stroke-width="{width}"/>')

        def bar(mid, v, color, decimals=0):
            a, b = x_at(0), x_at(v)
            svg.append(f'<rect x="{min(a,b)}" y="{mid-6}" width="{abs(a-b):.2f}" '
                       f'height="12" rx="2" fill="{color}"/>')
            # Mark the actual endpoint even when a change is smaller than a pixel.
            svg.append(f'<circle cx="{b}" cy="{mid}" r="4" fill="{color}"/>')
            label(1015, mid+6, signed(v, decimals)+" Pa", 17, color, 640, "end")

        return bar

    label(25, 41, "Deep M2 stress across the spring–neap cycle", 27, ink, 650)
    label(25, 72, "At eleven locations we split deep earthquakes by the phases of the local M2 and S2 tidal stresses.", 16, muted)
    label(25, 96, "They reinforce within a quarter cycle of each other (spring half) and oppose each other otherwise (neap half).", 16, muted)
    label(25, 138, "Era", 15, muted, 600)
    label(129, 138, "M2 and S2", 15, muted, 600)
    label(290, 138, "Events", 15, muted, 600, "end")
    label(347, 138, "Cells", 15, muted, 600, "end")
    label(1015, 138, "M2 excess", 15, muted, 600, "end")
    groups = [("all", "All phases", catalog), ("reinforcing", "Reinforcing", blue), ("opposing", "Opposing", purple)]
    bar = scale([v for key, _, _ in groups for v in deep[key]["means_pa"]], 138, 470)
    for i, era in enumerate(["1986–99", "2000–13", "2014–25"]):
        top = 174+108*i
        label(25, top+6, era, 18, ink, 650)
        if i:
            rule(top-22)
        for j, (key, name, color) in enumerate(groups):
            y = top+32*j
            label(129, y+6, name, 16, color, 570)
            label(290, y+6, str(deep[key]["counts"][i]), 16, ink, 500, "end")
            label(347, y+6, str(deep[key]["cells"][i]), 16, muted, 500, "end")
            bar(y, deep[key]["means_pa"][i], color)

    label(25, 498, "Weighted means compare modeled M2 stress at deep event times (over 70 to 150 km) with 127 times in each year.", 15, muted)
    rule(521)
    label(25, 562, "How much did the deep minus shallow M2 gap change?", 23, ink, 650)
    label(25, 593, "Change from 1986–99 to 2014–25 in pascals. A negative value means the gap fell.", 16, muted)
    label(25, 617, "The last four models were fitted on other regions. The final two let the response vary between eras.", 16, muted)
    label(25, 657, "Timing assumption", 15, muted, 600)
    label(1015, 657, "Gap change", 15, muted, 600, "end")
    bar = scale([q["change_pa"] for q in changes], 657, 894)
    for i, (row, color) in enumerate(zip(changes, [catalog, physics, ink, ink, ink, ink], strict=True)):
        y = 691+36*i
        if i in (2, 4):
            rule(y-18)
        label(25, y+6, row["label"], 17, color, 560)
        bar(y, row["change_pa"], color, 1)
    lo, hi = map(signed, report["year_95_pa"])
    label(25, 920, f"Resampling whole years gives a central 95% range of {lo} to {hi} Pa for the change at event times.", 16, muted)
    label(25, 944, "The gap compares deep earthquakes with shallow ones (over 0 to 40 km). These results are exploratory.", 15, muted)
    return "\n".join(svg+["</g></svg>"])+"\n"


if __name__ == "__main__":
    src = Path(__file__).resolve().parents[1] / "research/loading/beats-results.json"
    print(figure(json.loads(src.read_text())), end="")
