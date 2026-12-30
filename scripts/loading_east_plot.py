"""Show both phase histories and their resampled contrasts using published summaries."""
from html import escape
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
INK,SLATE,LINE = "#142d3f","#435d70","#d2dee4"
OPP,REIN = "#a83b23","#006f75"


def signed(v):
    return f"{v:+.2f}".replace("-","−")


def figure(data):
    h = data["history"]
    out = ['<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1100 724" role="img" aria-labelledby="title desc">',
           '<title id="title">M2 stress phase in two cells at 127° E</title>',
           '<desc id="desc">Only the northern cell has a positive contrast. It has two early opposing earthquakes. All three resampling ranges cross zero.</desc>',
           '<rect width="1100" height="724" fill="#fff"/>',
           '<g font-family="Helvetica Neue, Arial, sans-serif">']

    def text(x,y,s,size=16,color=INK,bold=False,anchor="start"):
        weight = 700 if bold else 400
        out.append(f'<text x="{x}" y="{y}" font-size="{size}" font-weight="{weight}" '
                   f'text-anchor="{anchor}" fill="{color}">{escape(s)}</text>')

    def line(x,y,xx,yy,color=LINE,w=1):
        out.append(f'<path d="M{x:.2f} {y} L{xx:.2f} {yy}" stroke="{color}" stroke-width="{w}"/>')

    def dot(x,y,r,color):
        out.append(f'<circle cx="{x:.2f}" cy="{y}" r="{r}" fill="{color}"/>')

    text(38,45,"How the two locations differ at 127° E",31,bold=True)
    text(38,77,"Mean M2 cosine by period. Negative values place events closer to the modeled stress minimum.",18,SLATE)
    for x,label,color in ((755,"Opposing",OPP),(895,"Reinforcing",REIN)):
        dot(x,38,6,color)
        text(x+14,44,label,17,color,True)
    line(550,110,550,384)
    for col,(site,name) in enumerate((("south","2° N"),("north","6° N"))):
        group = h[site]
        x = 38+col*532
        zero = x+228
        text(x,132,name,24,bold=True)
        text(x+84,131,f'{group["n"]} earthquakes',17,SLATE)
        for v,t in ((-.5,"−0.5"),(0,"0"),(.5,"+0.5")):
            a = zero+v*215
            text(a,166,t,15,SLATE,anchor="middle")
            line(a,177,a,382,LINE if v else "#8499aa",1 if v else 1.5)
        text(x+411,166,"Mean",15,SLATE,anchor="end")
        text(x+476,166,"Count",15,SLATE,anchor="end")
        for row,label in enumerate(("1990–99","2000–13","2014–25")):
            cy = 206+row*72
            text(x,cy+6,label,17,bold=True)
            for i,(key,color) in enumerate((("opposing",OPP),("reinforcing",REIN))):
                v = group["halves"][key]["projection"][row]
                n = group["counts"][row][1-i]
                y = cy-12+24*i
                line(zero,y,zero+215*v,y,color,10)
                text(x+411,y+6,signed(v),17,color,True,"end")
                text(x+467,y+6,str(n),17,color,True,"end")

    out.append('<rect x="20" y="408" width="1060" height="296" rx="10" fill="#f2f6f8"/>')
    text(39,448,"How much more did the mean decline during opposition?",23,bold=True)
    text(39,478,"Positive values favor a larger decline during opposition. Lines span the central 95% of year resamples.",17,SLATE)
    for v in (-1,0,1,2):
        xx = 416+v*178
        text(xx,515,"0" if not v else f"{v:+d}".replace("-","−"),16,SLATE,anchor="middle")
        line(xx,523,xx,645,"#8499aa" if not v else LINE,1.5 if not v else 1)
    text(854,515,"Contrast",15,SLATE,anchor="end")
    text(1040,515,"95% range",15,SLATE,anchor="end")
    for row,(key,label) in enumerate((("south","2° N"),("north","6° N"),("both","Both cells"))):
        y = 542+43*row
        d = h[key]["projection"]
        lo,hi = h[key]["projection_years"]["central_95"]
        text(39,y+6,label,18,bold=True)
        line(416+178*lo,y,416+178*hi,y,SLATE,2)
        for bound in (lo,hi):
            a = 416+178*bound
            line(a,y-6,a,y+6,SLATE,2)
        dot(416+178*d,y,7,INK)
        text(854,y+6,signed(d),18,INK,True,"end")
        text(1040,y+6,f"{signed(lo)} to {signed(hi)}",17,SLATE,anchor="end")
    text(39,681,"At 6° N the early opposing mean uses just two events. Omitting one gives a contrast of −0.01 or +1.44.",17,INK)
    return "\n".join([*out,"</g>","</svg>"])


if __name__=="__main__":
    print(figure(json.loads((ROOT/"research/loading/east-results.json").read_text())))
