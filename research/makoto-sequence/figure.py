"""Draw figure.svg from the published results. Needs the standard library only."""

import json
from pathlib import Path

HERE = Path(__file__).resolve().parent
INK, SOFT, GRID, ONE, TWO = "#191919", "#666666", "#e4e4e4", "#257de0", "#f47230"
WHEN = ("1 h", "6 h", "24 h", "72 h")


def draw(s):
    m = s["models"]["makoto"]
    bands, step, top = m["bands"], 32, 176
    second = top + step * len(bands) + 66
    height = second + 322
    out = [
        f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 900 {height}" role="img" aria-labelledby="t d">',
        '<title id="t">Chances after a large earthquake, and what they rest on</title>',
        '<desc id="d">Above, stated chances of an aftershock of M5 or more against how often one came. '
        "Below, what counting and place add to the forecast at four times.</desc>",
        f'<rect width="900" height="{height}" fill="white"/><g font-family="system-ui,sans-serif">',
    ]

    def text(x, y, s, size=15, fill=INK, weight=400, anchor="start"):
        out.append(f'<text x="{x:.1f}" y="{y:.1f}" font-size="{size}" fill="{fill}" font-weight="{weight}" text-anchor="{anchor}">{s}</text>')

    def rule(x, y, u, v, fill=GRID, width=1.0):
        out.append(f'<path d="M{x:.1f} {y:.1f}L{u:.1f} {v:.1f}" stroke="{fill}" stroke-width="{width}"/>')

    def dot(x, y, fill):
        out.append(f'<circle cx="{x:.1f}" cy="{y:.1f}" r="6" fill="{fill}" stroke="white" stroke-width="2"/>')

    text(24, 38, "When it is sure, it is right about 95% of the time", 21, INK, 650)
    text(24, 64, f"Chance of an M5+ in the next seven days, {s['rows']:,} forecasts after {s['main_shocks']:,} main shocks of M6+, 2014–26.", 15, SOFT)
    text(24, 85, "Grouped by the chance stated. It says yes or no in the bold groups. Every forecast used earlier years only.", 15, SOFT)
    dot(30, 111, ONE)
    text(44, 116, "Came true", 14)
    dot(136, 111, TWO)
    text(150, 116, "Stated", 14)
    left, right = 190, 760
    x = lambda v: left + (right - left) * v
    end = top + step * len(bands) - 14
    for v in (0, 0.25, 0.5, 0.75, 1):
        rule(x(v), top - 20, x(v), end)
        text(x(v), end + 20, f"{v:.0%}", 13, SOFT, 400, "middle")
    text(876, top - 26, "Forecasts", 13, SOFT, 400, "end")
    for i, b in enumerate(bands):
        y = top + step * i
        sure = b["high"] <= 0.1 or b["low"] >= 0.9
        text(24, y + 5, f"{b['low']:.0%} to {b['high']:.0%}", 15, INK, 650 if sure else 400)
        rule(x(b["stated"]), y, x(b["came_true"]), y, "#9c9c9c", 2)
        dot(x(b["stated"]), y, TWO)
        dot(x(b["came_true"]), y, ONE)
        text(876, y + 5, f"{b['n']:,}", 14, SOFT, 400, "end")

    text(24, second, "Place matters first, then the count takes over", 21, INK, 650)
    text(24, second + 26, "Gain in nats per forecast, by time since the main shock. Bars show 95% ranges.", 15, SOFT)
    base, tall, most = second + 274, 206, 0.2
    h = lambda v: base - tall * v / most
    for v in (0, 0.05, 0.1, 0.15, 0.2):
        rule(100, h(v), 640, h(v), "#9c9c9c" if v == 0 else GRID)
        text(88, h(v) + 5, f"{v:g}", 13, SOFT, 400, "end")
    at = [160 + 140 * i for i in range(4)]
    for name, fill, shift, label in (("watch - size", ONE, -7, ("Counting aftershocks", "over size alone")), ("both - watch", TWO, 7, ("Knowing the place", "once they are counted"))):
        v = [s["by_issue"][name][w] for w in WHEN]
        pts = " ".join(f"{a + shift:.1f},{h(b['value']):.1f}" for a, b in zip(at, v))
        out.append(f'<polyline points="{pts}" fill="none" stroke="{fill}" stroke-width="2"/>')
        for a, b in zip(at, v):
            rule(a + shift, h(max(b["low"], -0.02)), a + shift, h(min(b["high"], most)), fill, 2)
            dot(a + shift, h(b["value"]), fill)
        y = h(v[-1]["value"])
        text(662, y - 2, label[0], 14, INK, 650)
        text(662, y + 16, label[1], 14, SOFT)
    for a, w in zip(at, ("1 hour", "6 hours", "1 day", "3 days")):
        text(a, base + 32, w, 14, SOFT, 400, "middle")
    out.append("</g></svg>\n")
    return "\n".join(out)


if __name__ == "__main__":
    (HERE / "figure.svg").write_text(draw(json.loads((HERE / "results/scores.json").read_text())))
