"""Plot all eleven locations using only the aggregate slab results."""
import json
from pathlib import Path
from html import escape


def figure(result):
    ink, muted = "#142e43", "#455f76"
    svg = [
        '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1040 690" role="img" aria-labelledby="t d">',
        '<title id="t">Slab temperature samples and ocean timing at eleven locations</title>',
        '<desc id="d">Temperature varies as different earthquakes sample different parts of a slab. '
        'The primary model misses every positive to negative switch.</desc>',
        '<rect width="1040" height="690" fill="white"/>',
        '<g font-family="system-ui,sans-serif" style="font-variant-numeric:tabular-nums">',
    ]

    def label(x, y, value, size=15, color=ink, weight=400, align="start"):
        svg.append(f'<text x="{x}" y="{y}" font-size="{size}" font-weight="{weight}" '
                   f'fill="{color}" text-anchor="{align}">{escape(value)}</text>')

    def box(x, y, width, height, fill):
        svg.append(f'<rect x="{x}" y="{y}" width="{width}" height="{height}" rx="4" fill="{fill}"/>')

    def signed(v, n=0):
        return f"{v:+,.{n}f}".replace("-", "−")

    label(25, 39, "Earthquakes sample different parts of each slab", 26, ink, 650)
    label(25, 71, "Every row is a 1° cell. The gap is the deep minus shallow ocean timing excess, in pascals.", 17, muted)
    label(25, 122, "Cell center", 16, muted, 600)
    label(273, 122, "Mantle samples", 16, muted, 600, "middle")
    label(550, 122, "Mean modeled temperature", 16, muted, 600, "middle")
    label(874, 122, "Gap change from first to last", 16, muted, 600, "middle")
    for i, era in enumerate(["1986–99", "2000–13", "2014–25"]):
        label(197+76*i, 150, era, 13, muted, 500, "middle")
        label(452+98*i, 150, era, 13, muted, 500, "middle")
    label(847, 150, "Catalog times", 14, muted, 500, "end")
    label(989, 150, "Model", 14, muted, 500, "end")
    for i, row in enumerate(result["cells"]):
        y = 180+39*i
        if i % 2 == 0:
            box(14, y-22, 1010, 36, "#f3f6f9")
        a, b = row["center"]
        label(25, y+1, f"{abs(a)}°{'S' if a < 0 else 'N'}  {abs(b)}°{'W' if b < 0 else 'E'}", 15, ink, 550)
        for j, (count, t) in enumerate(zip(row["mantle_counts"], row["mean_temperature_c"])):
            label(197+j*76, y+1, f'{count} / {row["counts"][2*j+1]}', 15, muted, 400, "middle")
            x = 452+98*j
            if t is None:
                label(x, y+1, "—", 17, muted, 400, "middle")
            else:
                color = ["#d0e7f8", "#e1f0f6", "#faebcf", "#ffdab8", "#f9b795"][sum(t >= k for k in (400,500,600,700))]
                box(x-47, y-21, 94, 34, color)
                label(x, y+1, f"{t:.0f} °C", 15, ink, 500, "middle")
        for key, x, n in [("observed_pa", 847, 0), ("full_pa", 989, 2)]:
            gaps = row[key]
            label(x, y+1, signed(gaps[-1]-gaps[0], n), 16, ink, 550, "end")
    label(25, 622, "Fractions show how many deep events qualified. A dash means none qualified in that era.", 16, muted)
    label(25, 650, "The gaps use all events. Unmatched receivers keep the earlier fault model. Temperatures come from", 16, muted)
    label(25, 673, "fixed regional sections by van Keken and Wilson. Differences across columns reflect where events occurred.", 16, muted)
    return "\n".join(svg+["</g></svg>"])


if __name__ == "__main__":
    src = Path(__file__).resolve().parents[1] / "research/loading/petrology-results.json"
    print(figure(json.loads(src.read_text())))
