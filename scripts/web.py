"""Pack committed research inputs into small files for the browser.

    python3 scripts/web.py

Reads data/, writes public/data/. Values are only rounded or regrouped.
"""

import csv
import json
from collections import defaultdict
from datetime import datetime, timezone
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
DATA = ROOT / "data"
OUT = ROOT / "public" / "data"


def rows(name):
    with (DATA / name).open(encoding="utf-8", newline="") as stream:
        yield from csv.DictReader(stream)


def save(name, value):
    path = OUT / name
    path.write_text(json.dumps(value, separators=(",", ":")) + "\n", encoding="utf-8")
    print(f"{name}: {path.stat().st_size / 1e6:.2f} MB")


def stations():
    """Sites with a station on record, with first and last year in operation."""
    sites = {}
    for r in rows("stations.csv"):
        key = round(float(r["latitude"]), 2), round(float(r["longitude"]), 2)
        a, b = int(r["start"][:4]), int(r["end"][:4])
        old = sites.get(key, (a, b))
        sites[key] = min(a, old[0]), max(b, old[1])
    save("stations.json", {"columns": ["latitude", "longitude", "first_year", "last_year"], "sites": [[*k, *v] for k, v in sorted(sites.items())]})


def slabs():
    """Slab2 depths in tenths of a kilometre on each slab's 0.2 degree rows."""
    out = defaultdict(lambda: defaultdict(list))
    for r in rows("reference/slab2.csv"):
        i, j = round(float(r["latitude"]) * 5), round(float(r["longitude"]) * 5)
        out[r["slab"]][i].append((j, round(float(r["depth"]) * 10)))
    packed = {}
    for slab, lines in out.items():
        runs = []
        for i, line in sorted(lines.items()):
            line.sort()
            start = 0
            for k in range(1, len(line) + 1):
                if k == len(line) or line[k][0] != line[k - 1][0] + 1:
                    runs.append([i, line[start][0], *[z for _, z in line[start:k]]])
                    start = k
        packed[slab] = runs
    save("slab2.json", {"step": 0.2, "unit_km": 0.1, "run": ["latitude index", "first longitude index", "depths"], "slabs": packed})


def antarctica():
    events = []
    zero = datetime(2000, 1, 1, tzinfo=timezone.utc)
    near = 0
    for r in rows("antarctica/catalog.csv"):
        lat, lon = float(r["latitude"]), float(r["longitude"])
        # A coarse box around Erebus holds most of the catalog. The page shows
        # its count, not 48,000 overlapping dots.
        if abs(lat + 77.53) < 0.45 and abs(lon - 167.17) < 2.08:
            near += 1
            continue
        t = datetime.fromisoformat(r["time"].replace("Z", "+00:00"))
        events.append([round(lat, 3), round(lon, 3), round(float(r["depth"]), 1), round(float(r["mag"]), 1), (t - zero).days, round(float(r["horizontal_error"])), round(float(r["depth_error"]))])
    save("antarctica-events.json", {"columns": ["latitude", "longitude", "depth_km", "magnitude", "days_since_2000", "horizontal_error_km", "depth_error_km"], "omitted_near_erebus": near, "events": events})
    fields = json.loads((DATA / "antarctica" / "fields.json").read_text())
    pack = lambda key, k: [None if v is None else round(v / k) for v in fields[key]]
    save("antarctica-fields.json", {**{k: fields[k] for k in ("projection", "step_km", "size", "origin_km", "order")}, "bed_10m": pack("bed_m", 10), "temperature_150km": pack("temperature_150km", 1)})
    sites = {}
    for r in rows("antarctica/stations.csv"):
        key = round(float(r["latitude"]), 2), round(float(r["longitude"]), 2)
        a, b = int(r["start"][:4]), int(r["end"][:4])
        old = sites.get(key, (a, b))
        sites[key] = min(a, old[0]), max(b, old[1])
    save("antarctica-stations.json", {"columns": ["latitude", "longitude", "first_year", "last_year"], "sites": [[*k, *v] for k, v in sorted(sites.items())]})


def quality():
    """Reported errors in catalog.csv order, or null where none was given."""
    table = {r["id"]: r for r in rows("quality.csv")}
    pick = lambda r, k: round(float(r[k])) if r[k] else None
    order = [table[r["id"]] for r in rows("catalog.csv")]
    save("quality.json", {"order": "catalog.csv", "horizontal_error_km": [pick(r, "horizontal_error") for r in order], "depth_error_km": [pick(r, "depth_error") for r in order]})


if __name__ == "__main__":
    quality()
    stations()
    slabs()
    antarctica()
