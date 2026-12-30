"""Plot the M2 contrasts and fitted aftershock fractions from the study."""
from html import escape
import json
import math
from pathlib import Path


def signed(v, digits):
    if not round(v,digits):
        return f"{0:.{digits}f}"
    return f"{v:+,.{digits}f}".replace("-", "−")


def figure(report):
    rows, groups = (report["chart"][key] for key in ("rows","groups"))
    ink, muted, grid = "#142e43", "#455f76", "#dce5ec"
    blue, teal, purple = "#12629b", "#006e62", "#7941a8"
    first = 230
    divider = first+46*(len(rows)-1)+42
    second = divider+147
    bottom = second+44*(len(groups)-1)+37
    height = bottom+91
    svg = [
        f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1130 {height}" role="img" aria-labelledby="title desc">',
        '<title id="title">Earthquake sequences and the M2 reversal during opposing tides</title>',
        '<desc id="desc">The upper panel compares the extra decline in modeled lunar M2 stress and '
        'mean phase cosine during opposition. Horizontal lines show 95% ranges from resampling years. '
        'The lower panel gives fitted aftershock fractions by group.</desc>',
        f'<rect width="1130" height="{height}" fill="white"/>',
        '<g font-family="system-ui,sans-serif" style="font-variant-numeric:tabular-nums">',
    ]

    def label(x,y,text,size=16,color=ink,weight=400,anchor="start"):
        svg.append(f'<text x="{x}" y="{y}" text-anchor="{anchor}" fill="{color}" '
                   f'font-size="{size}" font-weight="{weight}">{escape(str(text))}</text>')

    def line(x,y,x2,y2,color=grid,width=1):
        svg.append(f'<path d="M{x} {y}L{x2} {y2}" stroke="{color}" stroke-width="{width}"/>')

    def dot(x,y,color):
        svg.append(f'<circle cx="{x}" cy="{y}" r="6" fill="{color}" stroke="white" stroke-width="1.4"/>')

    def axis(key,left,right,digits):
        values = [x for row in rows for x in (row[key],*row[key+"_range"])]
        lo,hi = min(0.,min(values)),max(0.,max(values))
        unit = 10**math.floor(math.log10(max((hi-lo)/4,10**-digits)))
        step = next(unit*f for f in (1,2,5,10) if unit*f >= (hi-lo)/4)
        a,b = math.floor(lo/step),math.ceil(hi/step)
        if a==b:
            a,b = -1,1

        def scale(x):
            return round(left+(right-left)*(x/step-a)/(b-a),2)

        places = max(0,-math.floor(math.log10(step)))
        for j in range(a,b+1):
            x = scale(j*step)
            line(x,first-25,x,divider-18,grid if j else "#7b92a6",1 if j else 1.8)
            if not j or (j in (a,b) and abs(x-scale(0))>=54):
                label(x,first-36,signed(j*step,places) if j else "0",14,muted,500,"middle")
        return scale

    label(26,41,"Earthquake sequences and the M2 reversal during opposing tides",28,ink,650)
    label(26,76,"We compared deep earthquakes at eleven locations from 1986 through 2025.",17,muted)
    label(26,104,"Positive values mean a larger decline from 1986–99 to 2014–25 during opposition than during reinforcement.",16,muted)
    label(26,153,"At earthquake times",19,ink,630)
    label(504,153,"Extra M2 decline (Pa)",18,blue,640,"middle")
    label(900,153,"Extra decline in mean cos(phase)",18,teal,640,"middle")
    label(26,194,"Sample or weighting",15,muted,580)
    label(334,194,"Events",15,muted,580,"end")
    axes = [("pa",axis("pa",392,616,1),blue,1,718),
            ("projection",axis("projection",788,1012,3),teal,3,1104)]
    for i,row in enumerate(rows):
        y = first+46*i
        label(26,y+6,row["label"],16,ink,550)
        label(334,y+6,row["n"],16,muted,520,"end")
        for key,scale,color,digits,right in axes:
            lo,hi = row[key+"_range"]
            line(scale(lo),y,scale(hi),y,color,2.5)
            for x in (scale(lo),scale(hi)):
                line(x,y-5,x,y+5,color,2)
            dot(scale(row[key]),y,color)
            label(right,y+6,signed(row[key],digits),17,color,630,"end")

    line(26,divider,1104,divider)
    label(26,divider+32,"Dots show the estimates. The lines span the middle 95% of results after resampling whole years.",16,muted)
    label(26,divider+76,"Estimated fraction of aftershocks in each group",23,ink,640)
    label(26,second-36,"Neighbor group",15,muted,580)
    label(334,second-36,"Events",15,muted,580,"end")
    for j in range(5):
        x = 392+155*j
        label(x,second-36,f"{25*j}%",14,muted,500,"middle")
        line(x,second-25,x,bottom-15)
    for i,g in enumerate(groups):
        y = second+44*i
        label(26,y+6,g["label"],16,ink,550)
        label(334,y+6,g["n"],16,muted,520,"end")
        end = round(392+620*g["prob"],2)
        line(392,y,end,y,purple,8)
        dot(end,y,purple)
        label(1104,y+6,f'{g["prob"]:.1%}',17,purple,630,"end")

    line(26,bottom,1104,bottom)
    label(26,bottom+30,"The phase cosine gives each earthquake unit amplitude. It equals +1 at the local M2 stress peak and −1 at the trough.",15,muted)
    label(26,bottom+59,"Ocean stresses and aftershock fractions are modeled. These exploratory results use previously studied locations and years.",15,muted)
    return "\n".join(svg+["</g></svg>"])+"\n"


if __name__=="__main__":
    src = Path(__file__).resolve().parents[1]/"research/loading/clusters-results.json"
    print(figure(json.loads(src.read_text())),end="")
