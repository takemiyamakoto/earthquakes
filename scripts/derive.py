"""Turn fetched sources into the compact inputs committed under data/.

    python3 scripts/derive.py            # all products whose sources are cached
    python3 scripts/derive.py antarctica # one product

Uses only the standard library. Everything here selects, rounds, projects or
resamples published values. Nothing is modelled.
"""

import csv
import json
import math
import struct
import sys
import zipfile
from datetime import datetime
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
CACHE = ROOT / ".cache" / "sources"
DATA = ROOT / "data"
rad = math.pi / 180


def write_csv(path, header, rows):
    path.parent.mkdir(parents=True, exist_ok=True)
    with path.open("w", encoding="utf-8", newline="") as stream:
        out = csv.writer(stream, lineterminator="\n")
        out.writerow(header)
        out.writerows(rows)
    print(f"{path.relative_to(ROOT)}: {len(rows):,} rows, {path.stat().st_size / 1e6:.2f} MB")


def trim(value, digits):
    text = f"{value:.{digits}f}"
    return text.rstrip("0").rstrip(".") if "." in text else text


def comcat(folder):
    for path in sorted((CACHE / folder).glob("*.csv")):
        with path.open(encoding="utf-8", newline="") as stream:
            yield from csv.DictReader(stream)


def history():
    """M4.8+ from 1990 through 2014, with the same bounds as catalog.csv."""
    rows, seen, dropped = [], set(), 0
    for r in comcat("comcat_history"):
        if r["id"] in seen or r["time"] >= "2015":
            continue
        seen.add(r["id"])
        if not r["depth"] or not 0 <= float(r["depth"]) <= 700 or float(r["mag"]) < 4.8:
            dropped += 1
            continue
        rows.append([r["id"], r["time"], r["latitude"], r["longitude"], r["depth"], r["mag"]])
    rows.sort(key=lambda r: (r[1], r[0]))
    print(f"history: dropped {dropped} events with missing or out-of-range depth")
    write_csv(DATA / "history.csv", ["id", "time", "latitude", "longitude", "depth", "mag"], rows)


def quality():
    """Reported uncertainty for the events already in catalog.csv."""
    with (DATA / "catalog.csv").open(encoding="utf-8", newline="") as stream:
        order = [r["id"] for r in csv.DictReader(stream)]
    full = {r["id"]: r for r in comcat("comcat_full")}
    fields = ["horizontalError", "depthError", "nst", "gap", "magType"]
    rows = [[i] + [full.get(i, {}).get(f, "") for f in fields] for i in order]
    print("quality: events without a match", sum(i not in full for i in order))
    write_csv(DATA / "quality.csv", ["id", "horizontal_error", "depth_error", "stations", "gap", "mag_type"], rows)


def slab2():
    """Slab2 depths on a common 0.2 degree lattice."""
    rows = []
    for path in sorted((CACHE / "slab2").glob("*_dep_*.xyz")):
        code = path.name[:3]
        for line in path.open(encoding="ascii"):
            lon, lat, z = line.split(",")
            if "N" in z.upper():
                continue
            x, y = round(float(lon) * 20), round(float(lat) * 20)
            if x % 4 or y % 4:
                continue
            lon = (x / 20 + 180) % 360 - 180
            rows.append([code, trim(y / 20, 2), trim(lon, 2), trim(-float(z), 1)])
    write_csv(DATA / "reference" / "slab2.csv", ["slab", "latitude", "longitude", "depth"], rows)


def stations(folder):
    path = CACHE / folder / "stations.txt"
    merged = {}
    for line in path.read_text("utf-8").splitlines()[1:]:
        net, code, lat, lon, _, _, start, end = line.split("|")
        # Networks can repeat a station once per epoch. Merge close positions.
        key = (net, code, round(float(lat), 1), round(float(lon), 1))
        end = end[:10] if end.strip() and end < "2100" else "2027-01-01"
        old = merged.get(key)
        merged[key] = [float(lat), float(lon), min(old[2], start[:10]) if old else start[:10],
                       max(old[3], end) if old else end]
    return [[k[0], k[1], trim(v[0], 3), trim(v[1], 3), v[2], v[3]] for k, v in sorted(merged.items())]


def coverage():
    header = ["network", "station", "latitude", "longitude", "start", "end"]
    write_csv(DATA / "stations.csv", header, stations("stations"))
    write_csv(DATA / "antarctica" / "stations.csv", header, stations("antarctic_stations"))


def packbits(data, size):
    out, i = bytearray(), 0
    while i < len(data) and len(out) < size:
        n = data[i]
        i += 1
        if n < 128:
            out += data[i:i + n + 1]
            i += n + 1
        elif n > 128:
            out += data[i:i + 1] * (257 - n)
            i += 1
    if len(out) != size:
        raise ValueError(f"PackBits length {len(out)}, expected {size}")
    return bytes(out)


def geotiff(blob):
    """Decode a little-endian, tiled, PackBits, single-band Float64 GeoTIFF."""
    (offset,), tags = struct.unpack("<I", blob[4:8]), {}
    (count,) = struct.unpack("<H", blob[offset:offset + 2])
    kinds = {3: "H", 4: "I", 12: "d"}
    for i in range(count):
        at = offset + 2 + 12 * i
        tag, kind, n = struct.unpack("<HHI", blob[at:at + 8])
        if kind not in kinds:
            continue
        size = struct.calcsize(kinds[kind]) * n
        start = at + 8 if size <= 4 else struct.unpack("<I", blob[at + 8:at + 12])[0]
        tags[tag] = struct.unpack(f"<{n}{kinds[kind]}", blob[start:start + size])
    if blob[:4] != b"II*\0" or tags[258] != (64,) or tags[259] != (32773,):
        raise ValueError("Unexpected GeoTIFF layout")
    width, height, tile = tags[256][0], tags[257][0], tags[322][0]
    grid = [[math.nan] * width for _ in range(height)]
    across = -(-width // tile)
    for k, (start, size) in enumerate(zip(tags[324], tags[325])):
        values = struct.unpack(f"<{tile * tile}d", packbits(blob[start:start + size], tile * tile * 8))
        top, left = k // across * tile, k % across * tile
        for j in range(min(tile, height - top)):
            row = values[j * tile:j * tile + min(tile, width - left)]
            grid[top + j][left:left + len(row)] = row
    return grid, tags[33550][0], tags[33922][3], tags[33922][4]


# Polar stereographic with true scale at 71 S on WGS84, EPSG:3031.
E2 = 0.00669437999014
E1 = math.sqrt(E2)


def _t(phi):
    s = E1 * math.sin(phi)
    return math.tan(math.pi / 4 - phi / 2) / ((1 - s) / (1 + s)) ** (E1 / 2)


SCALE = 6378137.0 * math.cos(71 * rad) / math.sqrt(1 - E2 * math.sin(71 * rad) ** 2) / _t(71 * rad)


def polar(lat, lon):
    r = SCALE * _t(-lat * rad)
    return r * math.sin(lon * rad), r * math.cos(lon * rad)


def geographic(x, y):
    t = math.hypot(x, y) / SCALE
    phi = math.pi / 2 - 2 * math.atan(t)
    for _ in range(8):
        s = E1 * math.sin(phi)
        phi = math.pi / 2 - 2 * math.atan(t * ((1 - s) / (1 + s)) ** (E1 / 2))
    return -phi / rad, math.atan2(x, y) / rad


def dods(blob):
    """DAP2 grid of Float32 values followed by its latitude and longitude."""
    text = blob[:blob.index(b"Data:\n")].decode("ascii")
    rows, cols = (int(text.split(f"[{k} = ")[1].split("]")[0]) for k in ("lat", "lon"))
    at = blob.index(b"Data:\n") + 6
    if struct.unpack(">II", blob[at:at + 8]) != (rows * cols,) * 2:
        raise ValueError("Unexpected DAP2 grid length")
    at += 8
    z = struct.unpack(f">{rows * cols}f", blob[at:at + 4 * rows * cols])
    at += 4 * rows * cols + 8
    lat = struct.unpack(f">{rows}d", blob[at:at + 8 * rows])
    at += 8 * rows + 8
    return lat, struct.unpack(f">{cols}d", blob[at:at + 8 * cols]), z


def antarctica():
    """Events, and independent bed and mantle fields on one 25 km polar grid."""
    raw = (CACHE / "antarctic_catalog" / "catalog.csv").read_text("utf-8-sig").splitlines()
    rows = []
    for r in csv.DictReader(line for line in raw if not line.startswith("#")):
        time = datetime.fromisoformat(r["time"]).isoformat(timespec="milliseconds")[:21] + "Z"
        horizontal = math.sqrt((float(r["ERlat"]) ** 2 + float(r["ERlon"]) ** 2) / 2)
        rows.append([time, trim(float(r["latitude"]), 4), trim(float(r["longitude"]), 4),
                     trim(float(r["depth"]), 2), r["Magnitude"], trim(horizontal, 1), trim(float(r["ERZ"]), 1)])
    rows.sort()
    write_csv(DATA / "antarctica" / "catalog.csv",
              ["time", "latitude", "longitude", "depth", "mag", "horizontal_error", "depth_error"], rows)

    layers = {}
    with zipfile.ZipFile(CACHE / "antarctic_lithosphere" / "Lithosphere_Model_Geotif.zip") as archive:
        for name, member in (("temperature_150km", "Temperture/T_150.tif"),
                             ("log10_viscosity_150km", "Viscosity/Vis_150.tif")):
            layers[name] = geotiff(archive.read(member))
    lat, lon, z = dods((CACHE / "antarctic_bed" / "bed.dods").read_bytes())
    step, size = 25, 249
    origin = -step * (size - 1) / 2

    def bed(x, y):
        phi, lam = geographic(x * 1000, y * 1000)
        if phi > lat[-1]:
            return None
        j = min(len(lat) - 1, max(0, round((phi - lat[0]) / (lat[1] - lat[0]))))
        i = round((lam - lon[0]) / (lon[1] - lon[0])) % len(lon)
        return z[j * len(lon) + i]

    out = {"projection": "EPSG:3031", "step_km": step, "size": size, "origin_km": origin,
           "order": "rows from south grid edge y = origin, columns from x = origin"}
    out["bed_m"] = []
    for name in layers:
        out[name] = []
    for j in range(size):
        for i in range(size):
            x, y = origin + step * i, origin + step * j
            value = bed(x, y)
            out["bed_m"].append(None if value is None else round(value))
            for name, (grid, pixel, left, top) in layers.items():
                col, row = (x * 1000 - left) / pixel - 0.5, (top - y * 1000) / pixel - 0.5
                a, b = round(col), round(row)
                v = grid[b][a] if 0 <= b < len(grid) and 0 <= a < len(grid[0]) else math.nan
                out[name].append(None if not math.isfinite(v) else round(v, 1 if name[0] == "t" else 2))
    path = DATA / "antarctica" / "fields.json"
    path.write_text(json.dumps(out, separators=(",", ":")) + "\n", "utf-8")
    print(f"{path.relative_to(ROOT)}: {path.stat().st_size / 1e6:.2f} MB")


PRODUCTS = {f.__name__: f for f in (history, quality, slab2, coverage, antarctica)}
if __name__ == "__main__":
    for name in sys.argv[1:] or PRODUCTS:
        PRODUCTS[name]()
