"""Seven case summaries with equal-area lower-hemisphere focal diagrams."""
from html import escape
import json
import math
from pathlib import Path

if __package__:
    from .loading_clusters_plot import signed
else:
    from loading_clusters_plot import signed

ROOT = Path(__file__).resolve().parents[1]
INK, DIM, RULE = "#132e43", "#465e73", "#dbe4ea"
BLUE, TEAL, PURPLE = "#105f9a", "#007164", "#7841a0"


def boundary(normal):
    """Positive side of n·ray, closed along the outward horizontal arc.

    USE coordinates. Project lower hemisphere to x east, y south.
    Rim arc sweeps through the bearing of the horizontal part of n.
    """
    u,s,e = normal
    h = math.hypot(s,e)
    if h < 1.e-10:
        return "" if u>0. else "M1 0A1 1 0 0 1 -1 0A1 1 0 0 1 1 0Z"
    def point(j):
        t = j*math.pi/64.
        a,b = math.cos(t),math.sin(t)
        d = h*math.sqrt(1+h*b)
        return (s*a+u*e*b)/d,(-e*a+u*s*b)/d
    points = [f"{x:.4f},{y:.4f}" for x,y in map(point,range(65))]
    return "M"+"L".join(points)+"A1 1 0 0 0 "+points[0]+"Z"


def mechanism(x,y,planes):
    # Positive first motions have equal signs on both factors of a
    # double couple. The light area is their exclusive-or.
    paths = "".join(map(boundary,planes))
    return (f'<g transform="translate({x} {y}) scale(22)">'
            f'<circle r="1" fill="{INK}"/><path d="{paths}" fill="white" fill-rule="evenodd"/>'
            f'<circle r="1" stroke="{INK}" stroke-width=".055" fill="none"/></g>')


def figure(report,targets):
    cases = report["cases"]
    svg = ['<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1200 750" role="img" '
           'aria-labelledby="title desc">',
           '<title id="title">Seven earthquakes near the low part of the modeled lunar cycle</title>',
           '<desc id="desc">Event date, focal mechanism, M2 phase at the centroid and at alternative '
           'times, modeled distance below the slab top, decade-long stress change on each plane and '
           'contribution to the extra opposing decline. All seven M2 cosines are negative. '
           'The estimated stress changes have both signs.</desc>',
           '<rect width="1200" height="750" fill="white"/>',
           '<g font-family="system-ui,sans-serif" style="font-variant-numeric:tabular-nums">']

    def text(x,y,t,size=16,color=INK,weight=400,anchor="start"):
        svg.append(f'<text x="{x}" y="{y}" text-anchor="{anchor}" fill="{color}" '
                   f'font-weight="{weight}" font-size="{size}">{escape(str(t))}</text>')

    def line(x,y,end,bottom,color=RULE,w=1):
        svg.append(f'<path d="M{x} {y}L{end} {bottom}" stroke="{color}" stroke-width="{w}"/>')

    def dot(x,y,color,r=5,open_dot=False):
        fill = "white" if open_dot else color
        svg.append(f'<circle cx="{x}" cy="{y}" r="{r}" fill="{fill}" stroke="{color}" stroke-width="2"/>')

    def axis(x,width,lo,hi,ticks):
        def scale(v):
            if not lo<=v<=hi:
                raise ValueError("mark would be clipped")
            return round(x+width*(v-lo)/(hi-lo),2)
        for v in ticks:
            a = scale(v)
            line(a,163,a,617,"#94a7b6" if v==0 else RULE)
            text(a,154,signed(v,0),14,DIM,500,"middle")
        return scale

    text(26,42,"All seven earthquakes fell on the negative side of the M2 cycle",27,INK,700)
    text(27,74,"Four of eleven locations   /   2014–25   /   One M4.0–4.7 neighbor in the preceding week per case",17,DIM)
    line(26,92,1174,92)
    for x,t in [(26,"Earthquake"),(192,"Mechanism"),(351,"M2 cosine"),(610,"Slab offset"),(815,"Prior stress"),(1047,"Contribution")]:
        text(x,123,t,18,INK,650)
    text(26,151,"UTC · cell center",14,DIM)
    text(192,151,"Lower hemisphere",14,DIM)
    text(776,154,"km",14,DIM)
    text(968,154,"kPa",14,DIM)
    text(1047,151,"Phase contrast",14,DIM)
    svg.append('<rect x="629" y="163" width="80" height="454" fill="#e6f3f1"/>')
    phase = axis(355,172,-1.,1.,[-1,0,1])
    slab = axis(605,120,-15.,60.,[0,50])
    stress = axis(815,150,-160.,90.,[-150,0])
    line(26,163,1174,163)
    for i,r in enumerate(cases):
        y = 195+65*i
        planes, = [q["planes"] for q in targets if q["date"]==r["date"] and q["free_depth"]==r["free_depth"]
                   and q["slab"] and
                   abs(q["slab"]["offset_km"]-r["slab"]["offset_km"])<1.e-7]
        line(26,y+32,1174,y+32)
        text(26,y+5,r["label"],18,BLUE,700)
        text(55,y-3,r["date"],16,INK,600)
        lat,lon = r["center"]
        location = f"{abs(lat)}°{'S' if lat<0 else 'N'} {abs(lon)}°{'W' if lon<0 else 'E'}"
        text(55,y+18,location,14,DIM)
        svg.append(mechanism(215,y,planes))
        text(249,y-2,r["fault"].capitalize(),15,INK,550)
        text(249,y+18,f'Mw {r["mw"]:.1f}',14,DIM)
        a,b = phase(r["cosine"]),phase(r["tides"]["time_opposing"]["cosine"])
        line(a,y,b,y,"#98b7cd",3)
        dot(b,y,BLUE,5,True)
        dot(a,y,BLUE,6)
        text(587,y+6,signed(r["cosine"],2),15,BLUE,600,"end")
        z = r["slab"]["offset_km"]
        dot(slab(z),y,TEAL)
        text(798,y+6,signed(z,1),15,TEAL,600,"end")
        a,b = r["history"]["decade_kpa"]
        line(stress(a),y,stress(b),y,PURPLE,3)
        dot(stress(a),y,PURPLE,4)
        dot(stress(b),y,PURPLE,4)
        text(1024,y+6,signed(.5*(a+b),1),15,PURPLE,600,"end")
        share = r["contribution"]["projection"]
        svg.append(f'<rect x="1047" y="{y+9}" width="{round(4300*share,2)}" height="6" fill="{BLUE}"/>')
        text(1047,y+1,signed(share,4),16,INK,600)
    dot(32,647,BLUE)
    text(47,652,"Centroid time",15)
    dot(185,647,BLUE,5,True)
    text(200,652,"Mean at other local opposing times",15)
    text(607,652,"Shading marks the assumed 50 km slab layer.",15,TEAL)
    text(26,686,"Purple dots show modeled ten-year stress transfer on both possible fault planes. Numbers give their mean.",16,DIM)
    text(26,714,"Contributions average over all orders of removal. The comparison is exploratory and cannot establish tidal triggering.",16,DIM)
    svg.append("</g></svg>")
    return "\n".join(svg)


if __name__=="__main__":
    data = json.loads((ROOT/"research/loading/seven-results.json").read_text())
    panel = json.loads((ROOT/".cache/loading/seven.json").read_text())
    print(figure(data,panel["targets"]))
