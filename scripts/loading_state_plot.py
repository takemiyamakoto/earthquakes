"""Write the eleven-cell comparison figure from the published aggregates."""
import json
from html import escape
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]


def figure(report):
    ink, muted, observed, model = "#192e40", "#485e70", "#087666", "#7240b6"
    parts = [
        '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1010 665" role="img" aria-labelledby="title desc">',
        '<title id="title">Ocean timing change at eleven locations</title>',
        '<desc id="desc">On a common scale, estimated changes stay close to zero. '
        'The weighted change is a decline of over 990 pascals at catalog times.</desc>',
        '<rect width="1010" height="665" fill="#fff"/>',
        '<g font-family="system-ui, sans-serif" style="font-variant-numeric:tabular-nums">',
    ]

    def text(x, y, s, size=16, color=ink, weight=400, align="start"):
        parts.append(f'<text x="{x}" y="{y}" text-anchor="{align}" font-weight="{weight}" '
                     f'font-size="{size}" fill="{color}">{escape(s)}</text>')

    def line(x1,y1,x2,y2,color,width=1):
        parts.append(f'<path d="M{x1} {y1}L{x2} {y2}" stroke="{color}" stroke-width="{width}"/>')

    def pos(value):
        return round(604+0.091*value, 2)

    def signed(value, decimals=0):
        return f"{value:+,.{decimals}f}".replace("-", "−") if value else "0"

    text(26,40,"The model misses the size of the change",26,ink,650)
    text(26,70,"Ocean timing gap in 2014–25 minus 1986–99, in pascals. The gap compares deep and shallow events.",16,muted)
    text(26,112,"Cell center",15,muted,600)
    text(149,112,"Events",15,muted,600,"end")
    text(880,112,"Catalog",15,observed,650,"end")
    text(978,112,"Model",15,model,650,"end")
    parts.append('<rect x="12" y="550" width="986" height="51" rx="5" fill="#edf2f6"/>')
    for n in range(-4000,2001,1000):
        x = pos(n)
        line(x,125,x,601, "#7d8e9c" if n == 0 else "#dfe5e9",1.5 if n == 0 else 1)
        text(x,112,signed(n),14,muted,500,"middle")

    rows = []
    for c in report["cells"]:
        lat, lon = c["center"]
        site = f"{abs(lat)}°{'S' if lat < 0 else 'N'}  {abs(lon)}°{'W' if lon < 0 else 'E'}"
        rows.append((site,sum(c["counts"]),*(c[k][-1]-c[k][0] for k in ("actual_pa","full_pa"))))
    rows.append(("Weighted",report["events"],report["observed"]["change_pa"],report["cases"]["full"]["change_pa"]))
    for i,(label,n,actual,fit) in enumerate(rows):
        last = i == len(rows)-1
        y = 144+38*i if not last else 576
        weight = 650 if last else 450
        text(26,y+5,label,15,ink,weight)
        text(149,y+5,str(n),15,ink,weight,"end")
        x, z = pos(actual), pos(fit)
        line(x,y,z,y,"#a6b4bf",2)
        parts.append(f'<circle cx="{x}" cy="{y}" r="5" fill="{observed}"/>')
        parts.append(f'<path d="M{z} {y-6}l6 6 -6 6 -6 -6Z" fill="{model}" stroke="white"/>')
        text(880,y+5,signed(actual),16,observed,weight,"end")
        text(978,y+5,signed(fit,1),16,model,weight,"end")
    text(26,633,"Circles show modeled ocean stress at catalog times. Diamonds show the rate-and-state expectation.",15,muted)
    parts.append('</g></svg>')
    return "\n".join(parts)+"\n"


if __name__ == "__main__":
    data = json.loads((ROOT/"research/loading/state-results.json").read_text())
    print(figure(data), end="")
