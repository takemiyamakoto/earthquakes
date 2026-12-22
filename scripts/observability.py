"""What the catalogs can and cannot show.

    python3 scripts/observability.py

Writes public/data/observation.json with regional magnitude of completeness,
depth reporting habits, location uncertainty and station spacing. None of the
geometry fits read this file. It exists so that an empty or flat patch of the
map can be checked against how well that patch was watched.
"""

import csv
import json
import math
from collections import Counter, defaultdict
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
DATA = ROOT / "data"
CACHE = ROOT / ".cache" / "sources"
R = 6371.0
rad = math.pi / 180
PINS = {5.0, 10.0, 33.0, 35.0}


def pinned(depth):
    """Depths assigned by convention rather than resolved by arrival times."""
    return depth in PINS or (depth >= 100 and depth % 50 == 0)


def completeness(mags, width=0.1):
    """Maximum curvature estimate plus 0.2, after Woessner and Wiemer (2005).

    Returns the magnitude of completeness, the Aki maximum likelihood b-value
    above it, its Shi and Bolt standard error and the number used.
    """
    if len(mags) < 50:
        return None
    bins = Counter(round(m / width) for m in mags)
    peak = max(bins, key=lambda k: (bins[k], -k))
    cut = peak + 2
    used = [m for m in mags if round(m / width) >= cut]
    if len(used) < 30:
        return None
    mean = sum(used) / len(used)
    b = math.log10(math.e) / (mean - (cut * width - width / 2))
    spread = sum((m - mean) ** 2 for m in used) / (len(used) * (len(used) - 1))
    return round(cut * width, 1), round(b, 3), round(2.3026 * b * b * math.sqrt(spread), 3), len(used)


def grid(step):
    """Cells of about equal area: `step` degrees tall, wider near the poles."""
    cells = []
    rows = round(180 / step)
    for i in range(rows):
        lat = -90 + step * (i + 0.5)
        n = max(1, round(360 / step * math.cos(lat * rad)))
        cells += [(lat, -180 + 360 * (j + 0.5) / n, 360 / n) for j in range(n)]
    return cells


def index(step, lat, lon):
    i = min(round(180 / step) - 1, int((lat + 90) / step))
    n = max(1, round(360 / step * math.cos((-90 + step * (i + 0.5)) * rad)))
    return i, int(((lon + 180) % 360) / 360 * n) % n


def xyz(lat, lon):
    return (math.cos(lat * rad) * math.cos(lon * rad), math.cos(lat * rad) * math.sin(lon * rad), math.sin(lat * rad))


def median(v):
    v = sorted(v)
    return v[len(v) // 2] if v else None


def rows(path):
    with path.open(encoding="utf-8", newline="") as stream:
        yield from csv.DictReader(stream)


def main():
    step = 5
    mags, depth, error, horizontal = (defaultdict(list) for _ in range(4))
    yearly = defaultdict(Counter)
    small = defaultdict(Counter)
    for path in sorted((CACHE / "comcat_full").glob("*.csv")):
        for r in rows(path):
            if r["mag"]:
                m = float(r["mag"])
                mags[index(step, float(r["latitude"]), float(r["longitude"]))].append(m)
                small[r["time"][:4]][round(m, 1)] += 1
    quality = {r["id"]: r for r in rows(DATA / "quality.csv")}
    for name in ("history.csv", "catalog.csv"):
        for r in rows(DATA / name):
            z, year = float(r["depth"]), r["time"][:4]
            c = yearly[year]
            c["n"] += 1
            c["ten"] += z == 10
            c["thirty_three"] += z == 33
            c["thirty_five"] += z == 35
            c["pinned"] += pinned(z)
            if name == "catalog.csv":
                cell = index(step, float(r["latitude"]), float(r["longitude"]))
                depth[cell].append(pinned(z))
                q = quality[r["id"]]
                if q["depth_error"] and not pinned(z):
                    error[cell].append(float(q["depth_error"]))
                if q["horizontal_error"]:
                    horizontal[cell].append(float(q["horizontal_error"]))
    stations = []
    opened, closed = Counter(), Counter()
    for r in rows(DATA / "stations.csv"):
        stations.append((float(r["latitude"]), float(r["longitude"]), r["start"], r["end"]))
        opened[r["start"][:4]] += 1
        closed[r["end"][:4]] += 1
    live = [s for s in stations if s[2] <= "2020-07-01" <= s[3]]
    points = [xyz(a, b) for a, b, *_ in live]
    cells = []
    for lat, lon, width in grid(step):
        key = index(step, lat, lon)
        p = xyz(lat, lon)
        dots = sorted((p[0] * q[0] + p[1] * q[1] + p[2] * q[2] for q in points), reverse=True)[:4]
        reach = R * math.acos(max(-1, min(1, dots[-1])))
        n = len(depth[key])
        c = completeness(mags[key])
        cells.append(
            {
                "lat": lat,
                "lon": round(lon, 3),
                "width": round(width, 3),
                "station_km": round(reach),
                "n": n,
                "pinned": round(sum(depth[key]) / n, 3) if n >= 10 else None,
                "depth_error": round(median(error[key]), 1) if len(error[key]) >= 10 else None,
                "horizontal_error": round(median(horizontal[key]), 1) if len(horizontal[key]) >= 10 else None,
                "completeness": c and c[0],
                "b": c and c[1],
                "b_error": c and c[2],
            }
        )
    known = [c for c in cells if c["completeness"]]
    out = {
        "sources": ["USGS ComCat M4.0+ 2015-2025", "USGS ComCat M4.8+ 1990-2025", "EarthScope FDSN station service"],
        "step": step,
        "station_date": "2020-07-01",
        "stations": len(live),
        "summary": {
            "cells": len(cells),
            "cells_with_completeness": len(known),
            "completeness_above_4_8": sum(c["completeness"] > 4.8 for c in known),
            "median_completeness": median([c["completeness"] for c in known]),
            "median_depth_error_km": median([c["depth_error"] for c in cells if c["depth_error"]]),
            "global": completeness([m for v in mags.values() for m in v]),
        },
        "years": [
            {"year": int(y), "n": c["n"], **{k: round(c[k] / c["n"], 4) for k in ("ten", "thirty_three", "thirty_five", "pinned")},
             "completeness": (completeness([m for m, k in small[y].items() for _ in range(k)]) or [None])[0]}
            for y, c in sorted(yearly.items())
        ],
        "cells": cells,
    }
    path = ROOT / "public" / "data" / "observation.json"
    path.write_text(json.dumps(out, separators=(",", ":")) + "\n", encoding="utf-8")
    print(json.dumps(out["summary"], indent=1), path.stat().st_size)
    print(*out["years"][:2], *out["years"][-3:], sep="\n")
    print("pinned vs completeness:", *sorted(((c["completeness"], c["lat"], round(c["lon"]), c["n"]) for c in known), reverse=True)[:12])


if __name__ == "__main__":
    main()
