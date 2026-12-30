"""Dissolve Natural Earth's land and minor island polygons into ocean edges.

    .cache/loading/py/bin/python -m pip install shapely==2.1.2 pyshp==2.3.1
    .cache/loading/py/bin/python scripts/loading_coast.py
    python3 scripts/loading_coast.py --verify  # offline, standard library
"""

import argparse
import json
import struct
from importlib.util import find_spec

if __package__:
    from . import loading_weather as weather
else:
    import loading_weather as weather


MANIFEST = weather.MANIFEST.with_name("coast.json")
RAW = weather.CACHE / "coast"
SCALE = 10_000_000
DATELINE = 180 * SCALE


def outlines(paths):
    import shapefile
    from shapely import Polygon, union_all

    # Treat all rings as filled. This also fills the Caspian Sea hole
    # and removes the little island shores inside it during the union.
    rings = []
    for path in paths:
        with shapefile.Reader(str(path)) as source:
            for shape in source.iterShapes():
                if shape.shapeType != shapefile.POLYGON:
                    raise ValueError(f"Unexpected shape in {path}")
                ends = [*shape.parts, len(shape.points)]
                for a, b in zip(ends, ends[1:]):
                    rings.append(Polygon(shape.points[a:b]))

    # Drop the internal cuts that divide continents and remove overlaps.
    land = union_all(rings, grid_size=1 / SCALE)
    if land.geom_type not in ("Polygon", "MultiPolygon") or not land.is_valid:
        raise ValueError("Expected valid land polygons")
    polygons = [land] if land.geom_type == "Polygon" else land.geoms
    return [p.exterior.coords for p in polygons]


def edges(rings):
    segments = []
    west, east = [], []
    for ring in rings:
        points = [(round(x * SCALE), round(y * SCALE)) for x, y in ring]
        for a, b in zip(points, points[1:]):
            if a == b or a[1] == b[1] == -90 * SCALE:
                continue  # Antarctica's bottom map edge
            if a[0] == b[0] and abs(a[0]) == DATELINE:
                continue  # map cuts at ±180°
            if abs(a[0] - b[0]) > SCALE:
                raise ValueError("Unexpected segment spanning over a degree of longitude")
            for x, y in (a, b):
                if x == -DATELINE:
                    west.append(y)
                if x == DATELINE:
                    east.append(y)
            segments.append((a, b))

    # Match the opposing ends by latitude. Small offsets in the source
    # map can otherwise create a gap across the wrap (up to ~160 m).
    snapped = {}
    for a, b in zip(sorted(west), sorted(east), strict=True):
        if abs(a - b) > 0.002 * SCALE:
            raise ValueError("Mismatched ends across the antimeridian")
        snapped[-DATELINE, a] = snapped[DATELINE, b] = (a + b) // 2

    def snap(p):
        return p[0], snapped.get(p, p[1])

    # Canonical order independent of polygon orientation or ring start.
    return sorted(tuple(sorted((snap(a), snap(b)))) for a, b in segments)


def derive(paths, out):
    with out.open("wb") as stream:
        for a, b in edges(outlines(paths)):
            stream.write(struct.pack("<4i", *a, *b))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--verify", action="store_true", help="verify cached bytes only")
    args = parser.parse_args()
    book = json.loads(MANIFEST.read_text(encoding="utf-8"))
    if not args.verify and not all(find_spec(p) for p in ("shapely", "shapefile")):
        parser.error("Install Shapely and pyshp as shown in scripts/loading_coast.py")
    out = weather.CACHE / "coast.bin"
    expected = book["outputs"][out.name]
    try:
        paths = []
        for name, record in book["inputs"].items():
            path = RAW / name
            if not args.verify and not path.exists():
                RAW.mkdir(parents=True, exist_ok=True)
                weather.fetch(path, record)
            weather.check_file(path, record)
            paths.append(path)
        if args.verify:
            weather.check_file(out, expected)
        else:
            part = out.with_suffix(".part")
            try:
                derive(paths, part)
                weather.check_file(part, expected)
                part.replace(out)
            finally:
                part.unlink(missing_ok=True)
    except ValueError as exc:
        parser.error(str(exc).replace(weather.MANIFEST.name, MANIFEST.name))
    print("Verified Natural Earth land, minor islands and ocean coast segments.")


if __name__ == "__main__":
    main()
