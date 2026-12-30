"""Draw M2 timing and lag projections from the eleven-cell aggregate results."""
from html import escape
import json
import math
from pathlib import Path


def figure(report):
    period = report["period_h"]
    groups = report["groups"]
    eras = [f"{a}–{b % 100:02d}" for a, b in report["eras"]]
    ink, muted, pale = "#142e43", "#455f76", "#dde6ed"
    colors = ("#047465", "#7442b4", "#b35416")
    dashes = ("none", "10 4", "3 5")
    svg = [
        '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1040 848" role="img" aria-labelledby="title desc">',
        '<title id="title">M2 timing at eleven locations</title>',
        '<desc id="desc">Clock hands show mean phase relative to peak modeled stress. '
        'Separate bars show phase concentration. The curves show the deep minus shallow '
        'timing gap when the same tidal cycle is shifted in time.</desc>',
        '<rect width="1040" height="848" fill="white"/>',
        '<g font-family="system-ui, sans-serif" style="font-variant-numeric:tabular-nums">',
    ]

    def text(x, y, s, size=16, color=ink, weight=400, anchor="start"):
        svg.append(f'<text x="{x}" y="{y}" text-anchor="{anchor}" fill="{color}" '
                   f'font-size="{size}" font-weight="{weight}">{escape(s)}</text>')

    def path(d, color, width=1, dash="none"):
        svg.append(f'<path d="{d}" stroke="{color}" stroke-width="{width}" '
                   f'stroke-dasharray="{dash}" stroke-linecap="round" fill="none"/>')

    def signed(v, decimals=0):
        if round(v, decimals) == 0:
            return "0"
        return f"{v:+,.{decimals}f}".replace("-", "−")

    def dial(cx, cy, row, color):
        # Clockwise angles: increasing M2 phase means time after the maximum.
        r = row["r"]
        svg.append(f'<circle cx="{cx}" cy="{cy}" r="47" fill="#f7f9fb" stroke="#aec1cf" stroke-width="1.5"/>')
        path(f"M{cx} {cy-47}v94 M{cx-47} {cy}h94", pale)
        path(f"M{cx} {cy-47}v8", ink, 2)
        text(cx, cy-55, "0", 14, muted, 550, "middle")
        text(cx, cy+65, f"±{period/2:.2f} h", 14, muted, 450, "middle")
        if r > 1.e-12 and row["phase_h"] is not None:
            # Only direction is encoded on the clock. Strength has its own scale.
            x = cx + 44*row["unit_im"]/r
            y = cy - 44*row["unit_re"]/r
            path(f"M{cx} {cy}L{x:.2f} {y:.2f}", color, 3)
            svg.append(f'<circle cx="{x:.2f}" cy="{y:.2f}" r="5" fill="{color}" stroke="white"/>')
            label = signed(row["phase_h"], 2)+" h"
            if row.get("year_disk_includes_zero", False):
                label += "†"
        else:
            label = "Undefined"
        svg.append(f'<circle cx="{cx}" cy="{cy}" r="3.5" fill="{color}"/>')
        text(cx+65, cy-23, label, 21, color, 650)
        text(cx+65, cy+1, f'{row["n"]} events', 15, muted)
        text(cx+65, cy+30, f"R = {r:.2f}", 15, ink, 550)
        svg.append(f'<rect x="{cx+65}" y="{cy+38}" width="116" height="7" rx="3" fill="{pale}"/>')
        svg.append(f'<rect x="{cx+65}" y="{cy+38}" width="{116*r:.2f}" height="7" rx="3" fill="{color}"/>')

    text(25, 40, "M2 timing at eleven locations", 27, ink, 650)
    text(25, 70, f"One turn takes {period:.2f} hours. Positive offsets run clockwise from peak local M2 Coulomb stress at the top.",
         16, muted)
    for i, label in enumerate(eras):
        text(295+292*i, 111, label, 19, colors[i], 650, "middle")
    for j, (key, label, depth) in enumerate([("shallow", "Shallow", "0–40 km"), ("deep", "Deep", "70–150 km")]):
        cy = 202+145*j
        text(25, cy-2, label, 18, ink, 650)
        text(25, cy+21, depth, 15, muted)
        for i, row in enumerate(groups[key]):
            dial(229+292*i, cy, row, colors[i])
    text(25, 449, "Each hand shows a mean phase. The bar shows concentration R from 0 (phases cancel) to 1 (all align).", 16, muted)
    text(25, 473, "† Resampling whole years gives a 95% region that includes zero. The mean direction is uncertain.", 16, muted)
    path("M25 493H1015", pale)
    text(25, 530, "Deep minus shallow gap over one M2 cycle", 22, ink, 650)
    text(25, 557, "The gap includes the strength of each tide. Lag measures hours before the earthquake centroid time.", 16, muted)

    def stress(row):
        return complex(row["real_pa"], row["imag_pa"])

    gaps = [stress(d)-stress(s) for s, d in zip(groups["shallow"], groups["deep"], strict=True)]
    limit = max(200, 200*math.ceil(max(map(abs, gaps))/200))
    left, right, middle, height = 109, 765, 680, 90

    def x_at(h):
        return left+(right-left)*h/period

    def y_at(v):
        return middle-v*height/limit

    for v in (-limit, -limit/2, 0, limit/2, limit):
        y = y_at(v)
        path(f"M{left} {y}H{right}", "#8da3b2" if v == 0 else pale, 1.5 if v == 0 else 1)
        text(left-12, y+5, signed(v)+" Pa", 14, muted, 500, "end")
    for h in range(0, int(period)+1, 2):
        x = round(x_at(h), 2)
        path(f"M{x} {middle-height}v{2*height}", pale)
        text(x, 793, f"{h} h", 14, muted, 500, "middle")
    text(807, 603, "Gap at zero lag", 16, ink, 650)
    for i, g in enumerate(gaps):
        # Re(g exp(−iωh)) is the M2 projection h hours before the event.
        points = []
        for j in range(181):
            a = math.tau*j/180
            v = g.real*math.cos(a)+g.imag*math.sin(a)
            points.append(f"{x_at(period*j/180):.2f} {y_at(v):.2f}")
        path("M"+"L".join(points), colors[i], 3, dashes[i])
        svg.append(f'<circle cx="{left}" cy="{y_at(g.real):.2f}" r="4.5" fill="{colors[i]}" stroke="white"/>')
        y = 642+46*i
        path(f"M807 {y-5}h27", colors[i], 3, dashes[i])
        text(844, y, eras[i], 15, muted, 500)
        text(1013, y, signed(g.real)+" Pa", 16, colors[i], 650, "end")
    text(25, 830, "Exploratory comparison. The same phase recurs every cycle, so these offsets cannot identify a unique delay.",
         16, muted)
    return "\n".join(svg+["</g></svg>"])+"\n"


if __name__ == "__main__":
    src = Path(__file__).resolve().parents[1] / "research/loading/m2-results.json"
    print(figure(json.loads(src.read_text())), end="")
