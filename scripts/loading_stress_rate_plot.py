"""Draw deep-event loading rates and contrasts from the published study."""
from html import escape
import json
import math
from pathlib import Path


def signed(value, places):
    if not round(value, places):
        return f"{0:.{places}f}"
    return f"{value:+,.{places}f}".replace("-", "−")


def figure(report):
    data = report["chart"]
    rows = data["rows"]
    counts = data["counts"]
    n = sum(sum(counts[k]) for k in ("reinforcing", "opposing"))
    ink, muted, grid = "#142e43", "#455f76", "#dae4ed"
    blue, purple, teal = "#12629b", "#7941a8", "#006e62"
    first, step = 586, 36
    last = first + step*(len(rows)-1)
    height = last + 152
    svg = [
        f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1040 {height}" role="img" aria-labelledby="title desc">',
        '<title id="title">Tidal stress rate, shear direction and the M2 reversal at eleven locations</title>',
        '<desc id="desc">Weighted fractions of deep earthquakes when tidal stress was rising or shear favored slip, '
        'split by the alignment of local M2 and S2 stresses. A second chart compares the extra '
        'M2 decline during opposition at catalog times with regional model estimates and timing scores.</desc>',
        f'<rect width="1040" height="{height}" fill="white"/>',
        '<g font-family="system-ui,sans-serif" style="font-variant-numeric:tabular-nums">',
    ]

    def label(x, y, text, size=16, color=ink, weight=400, anchor="start"):
        svg.append(f'<text x="{x}" y="{y}" text-anchor="{anchor}" fill="{color}" '
                   f'font-size="{size}" font-weight="{weight}">{escape(str(text))}</text>')

    def line(x1, y1, x2, y2, color=grid, width=1):
        svg.append(f'<path d="M{x1} {y1}L{x2} {y2}" stroke="{color}" stroke-width="{width}"/>')

    def bar(start, end, y, color):
        svg.append(f'<rect x="{min(start,end)}" y="{y-5}" width="{abs(end-start):.2f}" '
                   f'height="10" rx="2" fill="{color}"/>')
        svg.append(f'<circle cx="{end}" cy="{y}" r="5" fill="{color}" stroke="white" stroke-width="1"/>')

    label(26, 41, "Tidal stress and shear direction at deep earthquakes", 27, ink, 650)
    label(26, 72, f"At {n} deep earthquakes in eleven locations, local M2 and S2 stresses reinforced or opposed each other.", 16, muted)
    label(26, 96, "Both weighted shares use all four tides. Shear favors slip when it acts along the catalog slip direction.", 16, muted)
    for x, title, anchor in [(26,"Era","start"), (152,"M2 and S2","start"), (317,"Events","end")]:
        label(x, 163, title, 15, muted, 600, anchor)
    metrics = (("rising", "Coulomb stress rising", 360, 656),
               ("helps_slip", "Shear favors slip", 712, 1012))
    width = 218
    for _, title, left, right in metrics:
        label(left+width/2, 136, title, 17, ink, 600, "middle")
        for pct in (0,50,100):
            x = left + width*pct//100
            label(x, 163, f"{pct}%", 14, muted, 500, "middle")
            line(x, 173, x, 405, "#899caf" if pct==50 else grid, 1.6 if pct==50 else 1)
    for i, era in enumerate(("1986–99","2000–13","2014–25")):
        top = 198 + 79*i
        label(26, top+20, era, 18, ink, 620)
        for j,(key,color) in enumerate((("reinforcing",blue),("opposing",purple))):
            y = top + 30*j
            label(152, y+5, key.capitalize(), 16, color, 550)
            label(317, y+5, counts[key][i], 16, ink, 500, "end")
            for metric, _, left, right in metrics:
                rate = data[metric][key][i]
                if not 0. <= rate <= 1.:
                    raise ValueError("expected a fraction between zero and one")
                bar(left, round(left+width*rate,2), y, color)
                label(right, y+5, f"{rate:.1%}", 17, color, 630, "end")
        if i<2:
            line(26, top+54, 1014, top+54)

    line(26, 421, 1014, 421)
    label(26, 462, "Extra decline in deep M2 stress during opposition", 23, ink, 640)
    label(26, 490, "Positive values mean a larger fall during opposition than during reinforcement, from 1986–99 to 2014–25.", 16, muted)
    label(26, 513, "Each model was fitted on other regions. The last two allow the response to change between eras.", 16, muted)
    label(26, 552, "Timing model", 15, muted, 600)
    label(868, 552, "Extra decline", 15, muted, 600, "end")
    label(1012, 552, "Timing gain", 15, muted, 600, "end")

    values = [r["contrast_pa"] for r in rows]
    lo,hi = min(0.,min(values)),max(0.,max(values))
    unit = 10**math.floor(math.log10(max((hi-lo)/4,1.)))
    tick = next(unit*k for k in (1,2,3,4,5,8,10) if unit*k >= (hi-lo)/4)
    a,b = min(-1,math.floor(lo/tick)),max(1,math.ceil(hi/tick))

    def scale(value):
        return round(294 + 422*(value/tick-a)/(b-a),2)

    for j in range(a,b+1):
        x = scale(tick*j)
        label(x, 552, signed(j*tick,0), 14, muted, 500, "middle")
        line(x, 562, x, last+17, grid if j else "#8097aa", 1 if j else 1.8)
    for i, row in enumerate(rows):
        color = teal if i==0 else ink
        y = first + i*step
        if i in (1,len(rows)-2):
            line(26, y-18, 1014, y-18)
        gain = row["gain_nats"]
        label(26, y+6, row["label"], 16, color, 650 if i==0 else 500)
        bar(scale(0.),scale(row["contrast_pa"]),y,color)
        label(868, y+6, signed(row["contrast_pa"],1)+" Pa", 16, color, 610, "end")
        label(1012, y+6, "—" if gain is None else signed(gain,4), 16, ink, 510, "end")

    line(26,last+31,1014,last+31)
    label(26, last+63, "Timing gain is the change in log probability per deep event relative to the steady stress level model, in nats.", 15, muted)
    label(26, last+87, "Positive gains favor the added terms. The stress calculations use the catalog mechanisms for all models.", 15, muted)
    label(26, last+121, "The deep sample spans depths over 70 km through 150 km. All stresses are modeled. This comparison is exploratory.", 15, muted)
    return "\n".join(svg+["</g></svg>"])+"\n"


if __name__ == "__main__":
    src = Path(__file__).resolve().parents[1]/"research/loading/stress-rate-results.json"
    print(figure(json.loads(src.read_text())), end="")
