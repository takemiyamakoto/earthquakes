"""Draw figure.svg and write results/fifths.json from the published results."""
import json, math
from look import bins, here, load

INK, SOFT, GRID, MARK = "#191919", "#666666", "#e4e4e4", "#257de0"
NAMES = {
    "depth": "Depth", "slab": "Position on a slab", "crust": "Crust thickness",
    "activity": "Recent and usual activity", "record": "Earlier sequences nearby",
    "mix": "Local share of larger shocks", "renewal": "Years since an equal shock",
    "style": "Fault type", "interface": "Fault aligned with slab", "shape": "Odd-shaped source",
    "slowness": "Slow rupture", "richness": "High-frequency energy",
}


def multiplier(r):
    return (r["makoto expected"] - r["background"]) / (r["universal expected"] - r["background"])


def draw(fifths, groups):
    top, step = 150, 46
    second = top + step * len(fifths) + 142
    height = second + 34 * len(groups) + 70
    out = [
        f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 900 {height}" role="img" aria-labelledby="t d">',
        '<title id="t">Aftershocks of large earthquakes against size alone, and what each input is worth</title>',
        '<desc id="d">Above, recorded aftershocks relative to a law that reads size only, for five equal groups '
        'ranked by the forecast. Below, what each kind of input is worth.</desc>',
        f'<rect width="900" height="{height}" fill="white"/>',
        '<g font-family="system-ui,sans-serif">',
    ]

    def text(x, y, s, size=15, fill=INK, weight=400, anchor="start"):
        s = str(s).replace("&", "&amp;").replace("<", "&lt;")
        out.append(f'<text x="{x:.1f}" y="{y:.1f}" font-size="{size}" fill="{fill}" font-weight="{weight}" text-anchor="{anchor}">{s}</text>')

    def rule(x, y, u, v, fill=GRID, width=1.):
        out.append(f'<path d="M{x:.1f} {y:.1f}L{u:.1f} {v:.1f}" stroke="{fill}" stroke-width="{width}"/>')

    def dot(lo, mid, hi, y):
        rule(lo, y, hi, y, MARK, 2)
        out.append(f'<circle cx="{mid:.1f}" cy="{y:.1f}" r="6" fill="{MARK}" stroke="white" stroke-width="2"/>')

    n = sum(f["parents"] for f in fifths)
    text(24, 38, "How many aftershocks followed, against what size alone predicts", 21, INK, 650)
    text(24, 64, f"{n:,} earthquakes of M6 and above, 2014–26, in five equal groups ranked by Makoto’s forecast.", 15, SOFT)
    text(24, 85, "Each forecast used earlier years only. Lines hold 95% of resamples.", 15, SOFT)
    left, right = 250, 730
    x = lambda v: left + (right - left) * (math.log10(v) + 1.6) / 2.3
    for v in (0.03, 0.1, 0.3, 1, 3):
        rule(x(v), top - 18, x(v), top + step * len(fifths) - 18, "#9c9c9c" if v == 1 else GRID)
        text(x(v), top - 26, f"{v}×", 13, SOFT, 400, "middle")
    text(right + 30, top - 26, "Had none", 13, SOFT)
    for i, f in enumerate(fifths):
        y = top + step * i + 6
        text(24, y + 5, ["Lowest fifth", "Second", "Middle", "Fourth", "Highest fifth"][i])
        text(190, y + 5, f"{f['ratio']:.2f}×" if f["ratio"] < 1 else f"{f['ratio']:.1f}×", 15, INK, 650, "end")
        dot(x(f["low"]), x(f["ratio"]), x(f["high"]), y)
        text(right + 30, y + 5, f"{f['none']:.0%}")
    text(24, second - 84, "What each kind of input is worth", 21, INK, 650)
    text(24, second - 60, "Score lost in later years when the law is refitted without it, in nats per earthquake.", 15, SOFT)
    text(24, second - 38, "Activity is mostly older sequences still running. In zones silent for a year it is worth nothing.", 15, SOFT)
    lo = min(0, min(g["low"] for g in groups))
    hi = max(g["high"] for g in groups)
    x = lambda v: left + 30 + (850 - left - 30) * (v - lo) / (hi - lo)
    bottom = second + 34 * len(groups) - 12
    unit = 0.01 if hi - lo < 0.06 else 0.02
    for k in range(math.ceil(lo / unit), int(hi / unit) + 1):
        rule(x(k * unit), second - 14, x(k * unit), bottom, GRID if k else "#9c9c9c")
        text(x(k * unit), bottom + 20, f"{k * unit:+.2f}" if k else "0", 13, SOFT, 400, "middle")
    for i, g in enumerate(groups):
        y = second + 34 * i
        text(24, y + 5, NAMES[g["group"]], 15, INK, 650 if g["passes"] else 400)
        dot(x(g["low"]), x(g["gain"]), x(g["high"]), y)
    out.append("</g></svg>")
    return "\n".join(out) + "\n"


def holm(rows):
    """Holm-corrected p over every group tested."""
    worst = 0.
    for k, r in enumerate(sorted(rows, key=lambda r: r["p"])):
        worst = max(worst, min(1., r["p"] * (len(rows) - k)))
        r["holm"] = worst


def judged():
    rows = []
    for tier, own in (("first", None), ("mechanism", {"style", "interface", "shape", "slowness", "richness"})):
        with open(f"{here}/results/groups-{tier}.json") as f:
            for g in json.load(f):
                if g["law"] == "makoto" and (own is None or g["group"] in own):
                    rows.append({"group": g["group"], "tier": tier, **g["later"],
                                 **{k: g[k]["gain"] for k in ("development", "later M5.0+", "unseen regions")}})
    assert len(rows) == 12
    holm(rows)
    for r in rows:
        r["passes"] = r["holm"] < 0.05 and min(r["development"], r["later M5.0+"], r["unseen regions"]) > 0
    return sorted(rows, key=lambda r: -r["gain"])


if __name__ == "__main__":
    later = [r for r in load("first") if r["year"] >= 2014]
    fifths = bins(later, multiplier, 5, "Later years, by forecast")
    groups = judged()
    for g in groups:
        print(f"{g['group']:10} {g['gain']:+.4f} [{g['low']:+.4f}, {g['high']:+.4f}] holm {g['holm']:.4f}  dev {g['development']:+.4f}  M5 {g['later M5.0+']:+.4f}  regions {g['unseen regions']:+.4f}  {'PASS' if g['passes'] else ''}")
    with open(f"{here}/results/fifths.json", "w") as f:
        json.dump({"fifths": fifths, "groups": groups}, f, indent=2)
    with open(f"{here}/figure.svg", "w") as f:
        f.write(draw(fifths, groups))
