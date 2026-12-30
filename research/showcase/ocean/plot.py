"""Draw from aggregate results only. All axes and labels use stated physical units."""
from html import escape
import json
import os
from pathlib import Path

ROOT = Path(__file__).resolve().parent
D = (ROOT.parents[2]/".cache/showcase/v1/ocean/replay"
     if os.environ.get("OCEAN_VERIFY")=="1" else ROOT/"results")
g = json.loads((D/"gauge-results.json").read_text())
s = json.loads((D/"stress-results.json").read_text())
ink,muted,gray,green,purple = "#132f3e","#496575","#c3d5dc","#00766c","#634ca3"
shapes = ['<svg xmlns="http://www.w3.org/2000/svg" width="1040" height="650" viewBox="0 0 1040 650" role="img">',
          '<title>Ocean timing changes and modeled M2 stress sensitivity</title>',
          '<desc>Neither change in relative M2 gauge delay excludes zero. Fault pressure changes the earthquake phase contrast much more than the water model.</desc>',
          '<rect width="1040" height="650" fill="#f7faf9"/>',
          '<g font-family="Arial, Helvetica, sans-serif" style="font-variant-numeric:tabular-nums">']


def line(x,y,u,v,c=gray,w=1):
    shapes.append(f'<path d="M{x:.2f},{y:.2f} L{u:.2f},{v:.2f}" stroke="{c}" stroke-width="{w}" stroke-linecap="round"/>')


def dot(x,y,r,c):
    shapes.append(f'<circle cx="{x:.2f}" cy="{y}" r="{r}" fill="{c}"/>')


def label(x,y,t,size=16,c=ink,w=400,align="start"):
    shapes.append(f'<text x="{x:.2f}" y="{y}" text-anchor="{align}" fill="{c}" font-size="{size}" font-weight="{w}">{escape(t)}</text>')


label(38,38,"01    WATER LEVELS    /    1990–99 TO 2014–25",15,green,700)
label(38,76,"Small changes in M2 timing at two coastal gauges",29,ink,700)
label(38,106,"Delay relative to Malakal, in minutes. Positive means later. Bars span 95% of paired year resamples.",17,muted)
x = lambda t: 575+t*48
for i in range(-6,7,2):
    line(x(i),130,x(i),205,gray if i else muted,1 if i else 1.5)
    label(x(i),228,str(i).replace("-","−"),15,muted,400,"middle")
for j,(site,name) in enumerate([("2","Bitung"),("6","Davao")]):
    v = g["paired"][site]["changes"]["coast_over_reference"]
    a,b = v["delay_minutes_95"][0]
    m = v["delay_minutes"][0]
    y = 151+36*j
    label(38,y+6,name,19,ink,600)
    line(x(a),y,x(b),y,green,4)
    dot(x(m),y,7,green)
    label(994,y+6,f"{m:+.1f} min",19,green,700,"end")
label(38,258,"Station moves and timing errors lie outside these bars. Davao’s archive flags a possible 12-minute offset.",16,muted)
line(38,282,1002,282)
label(38,315,"02    STRESS MODEL    /    80 INSPECTED EARTHQUAKES",15,purple,700)
label(38,352,"Fault pressure can change the sign of the contrast",28,ink,700)
label(38,382,"Change in mean M2 cosine during reinforcement minus the change during opposition, both cells pooled.",17,muted)
x = lambda t: 394+1000*t
for i in range(-1,6):
    line(x(i/10),402,x(i/10),554,gray if i else muted,1 if i else 1.5)
    label(x(i/10),578,f"{i/10:.1f}".replace("-","−"),15,muted,400,"middle")
for j,(key,name) in enumerate([("w3_d18_disk_100","Disk mean"),("w3_d18_field_100","Spatial pressure"),
                               ("local_3e-16","Local fluid   ·   3 × 10⁻¹⁶ m²"),
                               ("local_3e-17","Local fluid   ·   3 × 10⁻¹⁷ m²"),
                               ("local_3e-18","Local fluid   ·   3 × 10⁻¹⁸ m²")]):
    value = s["scenarios"][key]["both"]
    y = 418+j*30
    color = green if j<2 else purple
    label(38,y+6,name,17,ink,500)
    line(x(0),y,x(value),y,color,3)
    dot(x(value),y,6,color)
    label(995,y+6,f"{value:+.3f}".replace("-","−"),18,color,700,"end")
label(38,619,"Permeability scenarios are hypothetical. The earthquake phases do not identify a mechanism.",17,muted)
shapes.append("</g></svg>")
(D/"ocean.svg").write_text("\n".join(shapes)+"\n")
