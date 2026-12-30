"""Compact comparison of deep stress changes and the opposition contrast."""
from html import escape
import json
from pathlib import Path


def signed(value):
    return f"{value:+,.0f}".replace("-","−") if round(value) else "0"


def figure(report):
    s = report["samples"]
    main = s["expanded"]
    ink, muted, grid = "#142e43", "#455f76", "#dae4ed"
    blue, purple, teal = "#12629b", "#7941a8", "#006e62"
    svg = [
        '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1040 848" role="img" aria-labelledby="title desc">',
        '<title id="title">M2 stress changes during opposing and reinforcing tides</title>',
        '<desc id="desc">Deep earthquake stress changes from the first to last era. '
        'The opposing decline is larger across three samples, though year ranges span zero. '
        'In the expanded sample the solar contribution nearly cancels the lunar contrast.</desc>',
        '<rect width="1040" height="848" fill="#fff"/>',
        '<g font-family="system-ui,sans-serif" style="font-variant-numeric:tabular-nums">',
    ]

    def label(x,y,s,size=16,color=ink,weight=400,anchor="start"):
        svg.append(f'<text x="{x}" y="{y}" font-size="{size}" font-weight="{weight}" '
                   f'fill="{color}" text-anchor="{anchor}">{escape(str(s))}</text>')

    def line(x1,y1,x2,y2,color=grid,width=1):
        svg.append(f'<path d="M{x1} {y1}L{x2} {y2}" stroke="{color}" stroke-width="{width}"/>')

    def marker(x,y,c):
        svg.append(f'<circle cx="{x}" cy="{y}" r="6" fill="{c}" stroke="white" stroke-width="1.5"/>')

    def tick_axis(y,bottom,ticks,x_at):
        for t in ticks:
            x = x_at(t)
            line(x,y+10,x,bottom,grid if t else "#7993a8",1 if t else 1.6)
            label(x,y,signed(t),14,muted,500,"middle")

    label(26,41,"Did opposing tides show a larger decline?",27,ink,650)
    label(26,72,"Deep earthquakes at the same eleven locations, 2014–25 compared with 1986–99. All stresses are modeled, in Pa.",16,muted)
    label(26,115,"Deep M2 stress change at earthquake times",20,ink,630)
    for x,title,c in [(657,"Reinforcing",blue),(844,"Opposing",purple)]:
        marker(x,109,c)
        label(x+14,115,title,16,c,600)
    rows = [("original","Original · Mw ≥5.5"),("added","Added · 5.0 ≤ Mw <5.5"),("expanded","Together · Mw ≥5.0")]
    def x_at(t):
        return round(737+t*.335,2)
    tick_axis(151,325,[-1200,-900,-600,-300,0,300],x_at)
    label(26,151,"Sample",15,muted,600)
    label(277,151,"Deep",15,muted,600,"end")
    for i,(key,title) in enumerate(rows):
        y = 186+i*57
        v = s[key]
        label(26,y+5,title,16,ink,620 if i==2 else 450)
        label(277,y+5,v["deep"],17,ink,570,"end")
        for j,(name,c) in enumerate([("reinforcing",blue),("opposing",purple)]):
            a = v[name]["change_pa"]
            mid = y+10*(2*j-1)
            line(x_at(0),mid,x_at(a),mid,c,6)
            marker(x_at(a),mid,c)
            label(1008,mid+5,signed(a),16,c,600,"end")
    line(26,346,1014,346)
    label(26,385,"Extra decline during opposition",20,ink,630)
    label(26,412,"Positive values mean a larger fall during opposition. Lines span the middle 95% of whole-year resamples.",16,muted)
    def scale(t):
        return round(488+t*.187,2)
    tick_axis(450,612,[-1000,-500,0,500,1000,1500],scale)
    label(26,450,"Deep sample",15,muted,600)
    label(1010,450,"Estimate and range",15,muted,600,"end")
    for i,(key,title) in enumerate(rows):
        v = s[key]
        y = 484+i*52
        lo,hi = v["resample"]["year"]["central_95"]
        value = v["contrast_pa"]
        label(26,y+6,title.split(" ·")[0],17,ink,600 if i==2 else 450)
        a,b = scale(lo),scale(hi)
        line(a,y,b,y,teal,2)
        for px in [a,b]:
            line(px,y-7,px,y+7,teal,2)
        marker(scale(value),y,teal)
        label(854,y+6,signed(value),17,teal,650,"end")
        label(1010,y+6,f"{signed(lo)} to {signed(hi)}",15,muted,480,"end")
    line(26,633,1014,633)
    label(26,671,"What changes when we include the solar tide?",20,ink,630)
    for x,k,name,c in [(26,"contrast_pa","M2 · lunar",purple),(367,"s2_contrast_pa","S2 · solar",blue),
                       (708,"combined_contrast_pa","M2 + S2 together",teal)]:
        label(x,707,name,16,c,600)
        label(x,743,signed(main[k])+" Pa",27,c,660)
    label(26,789,"The bottom row uses the expanded sample and the same alignment groups for each stress calculation.",15,muted)
    label(26,816,"Deep means over 70 through 150 km. Counts include all three eras. The timing comparison is exploratory.",15,muted)
    return "\n".join(svg+["</g></svg>"])+"\n"


if __name__=="__main__":
    src = Path(__file__).resolve().parents[1]/"research/loading/opposition-results.json"
    print(figure(json.loads(src.read_text())),end="")
