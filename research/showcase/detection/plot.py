"""Draw only aggregates. No waveform samples leave the private cache."""
from html import escape
import json

from archive import HERE

INK='#132d3c'
MUTED='#49616b'
TEAL='#00695c'
OCHRE='#9f4f13'
BLUE='#274f92'


def draw():
    data=json.loads((HERE/'results/waveforms.json').read_bytes())
    labels=json.loads((HERE/'results/labels.json').read_bytes())
    summary=data['injections']['summary']
    svg=['<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1060 500" role="img" aria-labelledby="title desc">',
         '<title id="title">Recovery of injected arrivals and sensitivity of five case labels</title>',
         '<desc id="desc">Paired station restrictions in recorded background noise and simulated fractions of targets retaining a small neighbor under catalog perturbations.</desc>',
         '<rect width="1060" height="500" fill="#f7f8f4"/>',
         '<g font-family="system-ui, sans-serif">']
    def text(x,y,label,size=14,fill=INK,bold=False,anchor='start'):
        svg.append(f'<text x="{x}" y="{y}" font-size="{size}" text-anchor="{anchor}" fill="{fill}" font-weight="{650 if bold else 400}">{escape(label)}</text>')
    def line(x,y,x2,y2,color='#cbd7d5',weight=1):
        svg.append(f'<path d="M{x} {y} L{x2} {y2}" stroke="{color}" stroke-width="{weight}"/>')
    def dot(x,y,color):
        svg.append(f'<circle cx="{x}" cy="{y}" r="5" fill="{color}" stroke="white"/>')
    text(30,40,'What the network can recover',24,bold=True)
    text(30,71,'Injected P arrivals in recent recordings',16,bold=True)
    text(30,93,'Share detected at the central amplitude scale',14,MUTED)
    text(557,71,'How often each case keeps its M4 label',16,bold=True)
    text(557,93,'Fraction of 4,096 location and magnitude perturbations',14,MUTED)
    for j in range(5):
        y=365-55*j
        line(81,y,459,y)
        text(69,y+5,str(25*j)+'%',13,MUTED,anchor='end')
        x=627+94*j
        line(x,129,x,365)
        text(x,389,str(j*25)+'%',13,MUTED,anchor='middle')
    points=[100,212,324,436]
    for x,m in zip(points,['4.0','4.3','4.6','5.0'],strict=True):
        text(x,389,"M"+m,13,MUTED,anchor='middle')
    for ix,(key,label,color) in enumerate([('full','All usable',TEAL),('as_1995','1995 sites',BLUE),('as_1993','1993 sites',OCHRE)]):
        stats=summary['era_late']['networks'][key]
        x=53+149*ix
        line(x,421,x+21,421,color,3)
        text(x+27,426,label,14,color)
        prev=None
        for x,count in zip(points,stats['recovered'][5:9],strict=True):
            pos=(x,round(365-220*count/stats['supported'],2))
            if prev:
                line(*prev,*pos,color,2.5)
            dot(*pos,color)
            prev=pos
    for j,letter in enumerate('ABCEF'):
        y=148+50*j
        text(575,y+4,letter,15,bold=True)
        for name,color,dy in [('centroid_1',TEAL,-6),('origin_1',OCHRE,6)]:
            p=labels['estimates'][name]['case_support'][letter]
            x=round(627+376*p,2)
            line(627,y+dy,x,y+dy,color,3)
            dot(x,y+dy,color)
    for x,color,lab in [(565,TEAL,'Fixed centroid'),(762,OCHRE,'Two USGS origins')]:
        dot(x,421,color)
        text(x+14,426,lab,14,color)
    line(30,449,1025,449)
    text(30,477,'These are conditional simulations. They cannot establish historical catalog completeness or tidal triggering.',15,MUTED)
    svg.append('</g></svg>')
    return '\n'.join(svg)+'\n'


if __name__=='__main__':
    print(draw(),end='')
