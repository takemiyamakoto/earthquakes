"""Build an offline case explorer and static sensitivity chart from aggregates."""
import json
import os
from pathlib import Path

HERE = Path(__file__).resolve().parent
OUTPUT = Path(os.environ.get("TIDES_SCRATCH", HERE))
MARGINS = (0, 5, 10, 15)


def data(name):
    return json.loads((OUTPUT / "results" / f"{name}.json").read_text())


def sign(v, digits=3):
    return f"{v:+.{digits}f}".replace("-", "−")


def score(q):
    return [q["estimate"], *q["years"]["central95"], q["years"]["supported"]]


def inputs():
    c, e = data("circular"), data("exposure")["exposure"]
    cases = [v for v in c["cases"] if v["center"][1] == 127]
    summaries = []
    for w in MARGINS:
        o = c["sensitivity"][f"margin_{w}"]
        summaries.append({"width": w, "n": o["local"]["n"], "counts": o["local"]["by_cell"],
                          "rows": [score(v["cos"]) for v in
                                   (o["north"], o["south"], o["north_minus_south"], o["local"]["original"])]})
    samples = {}
    for key in ("local", "eleven", "external"):
        def details(time):
            a = e[f"0_{time}"][key]["2014–25"]["opposing_neighbor"]
            return [a[k] for k in ("n_with_alternatives", "same_status_observed_mean",
                                    "same_status_leave_event_out_mean")]
        samples[key] = [details("three_hours"), details("same_hour")]
    return {"cases": cases, "gaps": summaries, "samples": samples}


def graphic(s):
    """Direct labels, independent scales for each projection and paired interval."""
    lines = ['''<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 980 470" width="980" height="470" role="img" aria-labelledby="title desc">
<title id="title">The northern contrast falls sharply past a five-degree exclusion</title>
<desc id="desc">The cosine contrast changes sign in the northern cell. All paired north minus south intervals cross zero.</desc>
<style>text{fill:#e8f5f7;font-family:Arial,sans-serif;font-size:16px}.dim{fill:#abc2cc;font-size:14px}.bold{font-weight:bold}.north{fill:#ffb386}.south{fill:#73dacf}</style>
<rect width="980" height="470" fill="#081a27"/>
<text x="34" y="40" class="bold" style="font-size:24px">One boundary changes the northern contrast</text>
<text x="34" y="68" class="dim">Excluding M2–S2 separations near 90°   ·   1990–99 versus 2014–25   ·   Exploratory</text>
<text x="34" y="113" class="north bold">6° N</text><text x="100" y="113" class="south bold">2° N</text>
<text x="162" y="113" class="dim">Change in phase cosine by tidal half</text>
<text x="522" y="113" class="bold">North minus south</text>
<text x="720" y="113" class="dim">95% range by year</text>''']
    for y in [1., .5, 0., -.5]:
        py = 301-142*y
        lines.append(f'<path d="M81 {py}H458" stroke="#355061"/><text x="66" y="{py+5}" class="dim" text-anchor="end">{sign(y,1) if y else "0"}</text>')
    for a in [-1, 0, 1, 2]:
        px = 675 + a*84
        lines.append(f'<path d="M{px} 140V367" stroke="{"#abc2cc" if not a else "#355061"}"/><text x="{px}" y="397" class="dim" text-anchor="middle">{a}</text>')
    for k, hue in enumerate(("#ffb386", "#73dacf")):
        points = " ".join(f'{103+i*109},{301-142*g["rows"][k][0]}' for i, g in enumerate(s["gaps"]))
        lines.append(f'<polyline points="{points}" fill="none" stroke="{hue}" stroke-width="3"/>')
        for i, g in enumerate(s["gaps"]):
            x, y = 103+i*109, 301-142*g["rows"][k][0]
            lines.append(f'<circle cx="{x}" cy="{y}" r="5" fill="{hue}"/>')
            lines.append(f'<text x="{x + (13 if not k and i == 2 else 0)}" y="{y + (24 if k and i == 3 else -16)}" class="{"south" if k else "north"}" text-anchor="middle">{sign(g["rows"][k][0],2)}</text>')
    for i, g in enumerate(s["gaps"]):
        v, lo, hi, _ = g["rows"][2]
        py = 166+i*58
        lines.append(f'<text x="{103+109*i}" y="397" text-anchor="middle">{g["width"]}°</text>')
        lines.append(f'<text x="522" y="{py+5}">{g["width"]}°</text><path d="M{675+lo*84} {py}H{675+hi*84}" stroke="#9eb4c0" stroke-width="3"/>')
        lines.append(f'<circle cx="{675+v*84}" cy="{py}" r="6" fill="#f2feff"/><text x="946" y="{py+5}" text-anchor="end">{sign(v,2)}</text>')
    lines.append('''<path d="M34 418H946" stroke="#355061"/>
<text x="34" y="446" class="dim">Only one early opposing event remains at 6° N after the 10° exclusion. Every paired range spans zero.</text></svg>''')
    return "\n".join(lines)+"\n"


def build():
    summary = inputs()
    page = (HERE / "viewer.in").read_text().replace("__SUMMARY__", json.dumps(summary, separators=(",", ":")))
    return page, graphic(summary)


if __name__ == "__main__":
    html, svg = build()
    (OUTPUT / "viewer.html").write_text(html)
    (OUTPUT / "sensitivity.svg").write_text(svg)
