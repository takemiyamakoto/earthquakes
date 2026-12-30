"""Compare the original seven to the external sample using published summaries."""
from html import escape
import json
from pathlib import Path

if __package__:
    from .loading_clusters_plot import signed
else:
    from loading_clusters_plot import signed

ROOT = Path(__file__).resolve().parents[1]
INK, DIM, RULE = "#122e43", "#455f73", "#dae4ec"
BLUE, TEAL, PURPLE = "#105f9a", "#007164", "#7841a0"


def figure(data):
    parts = [
        '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1100 805" role="img" '
        'aria-labelledby="title desc">',
        '<title id="title">The seven-event M2 pattern in other subduction zones</title>',
        '<desc id="desc">The original seven have negative phase cosines. Three out of seven '
        'matched cases elsewhere have negative phase cosines. The whole-year ranges on the '
        'other slabs span zero for both the phase and the timing contrasts.</desc>',
        '<rect width="1100" height="805" fill="white"/>',
        '<g font-family="system-ui,sans-serif" style="font-variant-numeric:tabular-nums">',
    ]

    def label(x,y,v,size=16,color=INK,weight=400,anchor="start"):
        parts.append(f'<text x="{x}" y="{y}" text-anchor="{anchor}" fill="{color}" '
                     f'font-size="{size}" font-weight="{weight}">{escape(str(v))}</text>')

    def line(x,y,a,b,color=RULE,width=1):
        parts.append(f'<path d="M{x} {y}L{a} {b}" fill="none" stroke="{color}" stroke-width="{width}"/>')

    def mark(x,y,color,hollow=False):
        fill = "white" if hollow else color
        parts.append(f'<circle cx="{x}" cy="{y}" r="5.5" fill="{fill}" stroke="{color}" stroke-width="2.4"/>')

    def axis(left,right,top,bottom):
        def scale(v):
            if abs(v)>1.:
                raise ValueError("phase or interval exceeds the shown range")
            return round(left+.5*(v+1.)*(right-left),2)
        for tick in (-1.,-.5,0.,.5,1.):
            x = scale(tick)
            line(x,top,x,bottom,RULE if tick else "#829aad",1 if tick else 1.6)
            label(x,top-10,signed(tick,1),14,DIM,500,"middle")
        return scale

    label(28,42,"Do the seven earthquakes have counterparts on other slabs?",27,INK,700)
    label(28,75,"M2 phase cosine during opposing tides, 2014–25  ·  −1 at minimum lunar stress, +1 at maximum",17,DIM)
    line(28,97,1072,97)
    label(28,137,"One match per earthquake",20,INK,650)
    mark(442,131,BLUE)
    label(458,137,"Original",16)
    mark(571,131,TEAL,True)
    label(588,137,"Other slab",16)
    label(1070,136,"Phase cosine",15,DIM,500,"end")
    label(28,178,"Case",15,DIM,500)
    label(147,178,"Original",15,BLUE,600,"end")
    label(1070,178,"Match",15,TEAL,600,"end")
    scale = axis(190,966,188,470)
    for i,r in enumerate(sorted(data["analogues"]["rows"],key=lambda row:row["case"])):
        y = 208+40*i
        a,b = r["cosine"],r["other_cosine"]
        label(29,y+5,r["case"],17,INK,650)
        label(147,y+5,signed(a,3),16,BLUE,550,"end")
        label(1070,y+5,signed(b,3),16,TEAL,550,"end")
        line(scale(a),y,scale(b),y,"#aec3ce",2.6)
        mark(scale(a),y,BLUE)
        mark(scale(b),y,TEAL,True)
    parts.append('<rect x="22" y="470" width="1056" height="45" rx="4" fill="#ecf4f7"/>')
    avg = data["sets"]["any"]["observed"]
    other = data["analogues"]["mean"]
    label(29,498,"Avg",16,INK,700)
    label(147,498,signed(avg,3),16,BLUE,700,"end")
    label(1070,498,signed(other,3),16,TEAL,700,"end")
    line(scale(avg),492,scale(other),492,"#829aad",3)
    mark(scale(avg),492,BLUE)
    mark(scale(other),492,TEAL,True)
    label(28,558,"All eligible events on the other slabs",20,INK,650)
    label(1070,557,"Central 95% across resampled years",15,DIM,500,"end")
    scale = axis(416,874,605,741)
    for i,(title,entry,color) in enumerate((
        ("Opposing with a small neighbor",data["tests"]["all_opposing"]["cosine"],TEAL),
        ("Same, T axis closer to down-dip",data["tests"]["t_closer_opposing"]["cosine"],TEAL),
        ("Contrast, pooled events",data["endpoints"]["pooled"]["all"]["contrast"]["cosine"],PURPLE),
        ("Contrast, equal grid weights",data["endpoints"]["slab"]["all"]["contrast"]["cosine"],PURPLE))):
        value = entry["value"]
        lo,hi = entry.get("years",entry)["central_95"]
        y = 621+34*i
        line(scale(lo),y,scale(hi),y,color,2.5)
        for v in (lo,hi):
            line(scale(v),y-5,scale(v),y+5,color,1.5)
        mark(scale(value),y,color)
        label(28,y+5,title,16)
        label(371,y+5,signed(value,3),16,color,600,"end")
        label(1070,y+5,signed(lo,3)+" to "+signed(hi,3),15,DIM,500,"end")
    label(28,780,"The contrast measures the extra decline during opposition. The comparison is retrospective.",16,DIM)
    parts.append("</g></svg>")
    return "\n".join(parts)


if __name__=="__main__":
    print(figure(json.loads((ROOT/"research/loading/downdip-results.json").read_text())))
