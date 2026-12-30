"""Plot catalog and model changes and steady fault-band pressure transfer."""
import cmath
from html import escape
import json
import math
from pathlib import Path


def transfer(band, period_h, permeability):
    """Host-minus-undrained pressure transfer to the center, exp(+iωt)."""
    diffusivity = permeability/(band["eta_pa_s"]*band["storage_pa"])
    x = band["half_width_m"] * math.sqrt(math.pi/(3600*period_h*diffusivity))
    # Exponentially decreasing form also covers very short skin depths.
    z = cmath.exp(complex(-x, -x))
    return 2*z/(1+z*z)


def superscript(n):
    return str(n).translate(str.maketrans("-0123456789", "⁻⁰¹²³⁴⁵⁶⁷⁸⁹"))


def figure(report):
    rows = report["frequencies"]
    band = report["band"]
    ink, muted, pale = "#142e43", "#455f76", "#dde6ed"
    catalog, model = "#047465", "#b35416"
    blue, purple = "#12629b", "#7941a8"
    svg = [
        '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1040 860" role="img" aria-labelledby="title desc">',
        '<title id="title">Four tidal constituents at eleven locations</title>',
        '<desc id="desc">Stress changes at catalog times and under the hydraulic model, '
        'with ranges from resampling whole years. Below, the amplitude and lag of the '
        'pressure difference transmitted from the walls to the fault center.</desc>',
        '<rect width="1040" height="860" fill="white"/>',
        '<g font-family="system-ui, sans-serif" style="font-variant-numeric:tabular-nums">',
    ]

    def label(x, y, s, size=16, color=ink, weight=400, anchor="start"):
        svg.append(f'<text x="{x}" y="{y}" text-anchor="{anchor}" fill="{color}" '
                   f'font-size="{size}" font-weight="{weight}">{escape(s)}</text>')

    def path(d, color, width=1, dash="none", fill="none"):
        svg.append(f'<path d="{d}" stroke="{color}" stroke-width="{width}" fill="{fill}" '
                   f'stroke-dasharray="{dash}" stroke-linecap="round" stroke-linejoin="round"/>')

    def dot(x, y):
        svg.append(f'<circle cx="{x:.2f}" cy="{y}" r="6" fill="{catalog}" stroke="white" stroke-width="1.5"/>')

    def diamond(x, y):
        path(f"M{x:.2f} {y-7}l7 7 -7 7 -7 -7Z", "white", 1.5, fill=model)

    def signed(v, places=0):
        return f"{v:+,.{places}f}".replace("-", "−") if round(v, places) else "0"

    label(25, 41, "How the tidal stress gap changed at eleven locations", 27, ink, 650)
    label(25, 71, "Deep minus shallow excess Coulomb stress (Pa) in 2014–25 relative to 1986–99. Negative values mean the gap fell.", 16, muted)
    label(25, 114, "Tide", 15, muted, 600)
    label(132, 114, "Period", 15, muted, 600, "end")
    label(850, 114, "Event times", 15, catalog, 650, "end")
    label(1015, 114, "Hydraulic model", 15, model, 650, "end")
    dot(740, 109)
    diamond(874, 109)
    vmin = min(min(*q["year_95_pa"], q["observed_pa"], q["predicted_pa"]) for q in rows)
    vmax = max(max(*q["year_95_pa"], q["observed_pa"], q["predicted_pa"]) for q in rows)
    step = 400
    lo = min(-step, step*math.floor(vmin/step))
    hi = max(step, step*math.ceil(vmax/step))

    def xpos(v):
        return 170 + 524*(v-lo)/(hi-lo)

    for tick in range(lo, hi+1, step):
        x = round(xpos(tick), 2)
        path(f"M{x} 130V337", "#849aaa" if tick == 0 else pale, 1.6 if tick == 0 else 1)
        label(x, 114, signed(tick), 14, muted, 500, "middle")
    for i, q in enumerate(rows):
        y = 156+i*52
        label(25, y+5, q["name"], 18, ink, 650)
        label(132, y+5, f'{q["period_h"]:.2f} h', 15, muted, 450, "end")
        a, b = map(xpos, q["year_95_pa"])
        path(f"M{a:.2f} {y-5}H{b:.2f}M{a:.2f} {y-11}v12M{b:.2f} {y-11}v12", catalog, 2)
        dot(xpos(q["observed_pa"]), y-5)
        diamond(xpos(q["predicted_pa"]), y+8)
        label(850, y+5, signed(q["observed_pa"])+" Pa", 17, catalog, 650, "end")
        label(1015, y+5, signed(q["predicted_pa"], 2)+" Pa", 17, model, 650, "end")

    ranges = "Whiskers span the central 95% of whole-year resamples."
    if all(q["year_95_pa"][0] <= 0 <= q["year_95_pa"][1] for q in rows):
        ranges += " All four ranges include zero."
    label(25, 369, ranges+" Both columns use modeled stress.", 15, muted)
    path("M25 393H1015", pale)
    label(25, 432, "Pressure transmission through the fault zone", 23, ink, 650)
    label(25, 462, "The curves show the fraction of the pressure difference between the host rock and an undrained fault", 16, muted)
    label(25, 486, "that reaches the fault center under steady periodic loading.", 16, muted)

    left, right, top, bottom = 88, 666, 549, 721
    for v in range(0, 101, 25):
        y = bottom-(bottom-top)*v/100
        path(f"M{left} {y}H{right}", pale)
        label(left-12, y+5, f"{v}%", 14, muted, 500, "end")
    for n in range(-20, -13):
        x = round(left+(right-left)*(n+20)/6, 2)
        path(f"M{x} {bottom}V{top}", pale)
        label(x, bottom+23, "10"+superscript(n), 15, muted, 500, "middle")
    label((left+right)/2, bottom+52, "Permeability (m²)", 15, muted, 600, "middle")
    k0 = band["k0_m2"]
    ref = round(left+(right-left)*(math.log10(k0)+20)/6, 2)
    path(f"M{ref} {top}V{bottom}", muted, 1.5, "3 4")
    path("M88 520h29", blue, 3)
    label(127, 525, "M2 and S2", 15, blue, 600)
    path("M256 520h29", purple, 3, "6 4")
    label(295, 525, "K1 and O1", 15, purple, 600)
    path("M447 520h29", muted, 1.5, "3 4")
    label(486, 525, "Reference value", 15, muted, 550)
    exponent = math.floor(math.log10(k0))
    klabel = f"{k0/10**exponent:g} × 10{superscript(exponent)} m²"
    label(734, 525, f"At {klabel}", 17, ink, 650)
    for x, heading, anchor in [(734, "Tide", "start"), (913, "Amplitude", "end"), (1015, "Lag", "end")]:
        label(x, 557, heading, 15, muted, 600, anchor)
    for i, q in enumerate(rows):
        color, dash = (blue, "none") if q["name"] in ("M2", "S2") else (purple, "6 4")
        points = []
        for j in range(181):
            k = 10**(-20+6*j/180)
            v = abs(transfer(band, q["period_h"], k))
            points.append(f"{left+(right-left)*j/180:.2f} {bottom-(bottom-top)*v:.2f}")
        path("M"+"L".join(points), color, 2.5, dash)
        h = transfer(band, q["period_h"], k0)
        lag = -cmath.phase(h)*q["period_h"]/math.tau
        y = 593+40*i
        label(734, y, q["name"], 16, color, 650)
        label(913, y, f"{abs(h):.1%}", 16, ink, 500, "end")
        label(1015, y, f"{lag:.2f} h", 16, ink, 500, "end")

    label(25, 813, f"At the first half-cycle lag, {1/math.cosh(math.pi):.1%} of this pressure difference remains. The total stress also includes", 16, muted)
    label(25, 837, "local compression and shear. The hydraulic properties are assumed for the comparison.", 16, muted)
    return "\n".join(svg+["</g></svg>"])+"\n"


if __name__ == "__main__":
    src = Path(__file__).resolve().parents[1] / "research/loading/hydraulics-results.json"
    print(figure(json.loads(src.read_text())), end="")
