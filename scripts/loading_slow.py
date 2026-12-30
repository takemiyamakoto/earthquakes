"""Check slow-slip catalog support for the geodetic comparison.

Use only geolocated rows of the ten specified source tables, which can
overlap. They provide a distance screen, not a count of unique events.
The separate 800-point grid has aggregated detections and no event dates.
No forecasts, modeled susceptibility or seismicity proxies enter either
screen. Rerun without flags to fetch missing files and --verify offline.
"""
import argparse
import csv
import hashlib
import io
import json
import math
from pathlib import Path
from urllib.request import urlopen
from zipfile import ZipFile

CACHE = Path(__file__).resolve().parents[1] / ".cache" / "loading" / "geodesy" / "slow"
# Dascher-Cousineau & Bürgmann (2024), archived as doi:10.5281/zenodo.11095805.
# Request individual input files at the archived revision, skipping the
# restricted Japan SlowEqDatabase files and tables without point locations.
REV = "c9fe8dee7b49b003e2482c4ff464a3e3eee8fc6f"
BASE = f"https://raw.githubusercontent.com/keliankaz/global_SSE/{REV}/Datasets/Slow_slip_datasets/"
# SHA-256, delimiter (None = whitespace), year, latitude, longitude columns.
TABLES = {
    "Alaska/okada2023.txt": ("1ac2459fb1f301702c76984111e9524de841d78f5cae36c98736298b6b29029a", None, 0, 4, 3),
    "Cascadia/Michel2019.csv": ("7109aee986bf599c0b485b90e1bc9dd00844db0b75ebc18afa4bd8180377b5d7", "\t", 1, 3, 4),
    "Costa_Rica/Perry2023.csv": ("2e487d9aeb6b50fc41ad1951dc0e673e1b893e972ed6c3e5db41df818a69658a", ",", 0, 8, 7),
    "Costa_Rica/Xie2020.csv": ("333f2006de71335adc3cfede0765840c0f43fafcb444a3bd87cdc65938062cda", ",", 0, 9, 8),
    "Japan/Lou2023.csv": ("d8377838fc8ecce60ffa259846d22cc359ed329f8a581ed0caaa6e4ed96b6d81", ",", 1, 3, 2),
    "Mexico/ElYousfi2022.txt": ("8a123f56874326614b6d12f1a6aae34ad88723670335eed2275fac4440ccf89d", ",", 1, 4, 5),
    "Mexico/Rousset2017.txt": ("3582bff3ffd173a451c400fb3d9efc6f4c11899f57542a27e05cb80326d086d7", None, 3, 2, 1),
    "New_Zealand/v005_sf_nm_test018_m1_catalog.txt": (
        "bc7c1465629799560a8da76746a725272d67f01f1e56969974eb5439364bb044", "\t", 1, 9, 8),
    "South_America/jara2023.txt": ("52bb921d96804b53d697ca72c8d14cca735892514cc7b3e300b38356b61f68f8", ",", 8, 6, 5),
    "Taiwan/Chen2018.csv": ("ef02a5d1447a63ae7415207e85bcd449f66c2ae92969330f52bc9fdf5896d96e", ",", 0, 2, 3),
}
# Arroyo-Solórzano et al. (2026), doi:10.1029/2026JB033770. Read just
# their observed counts by slab point, never the model probability files.
ARCHIVE = "Repo_Notebooks.zip"
ARCHIVE_URL = f"https://zenodo.org/api/records/19592080/files/{ARCHIVE}/content"
ARCHIVE_SHA = "8d01e6f597a296e0d0a7ae3d73636352166f1e6c71e1f04cc6df18bf838b4161"
MEMBER = "1_Datasets/DB_slab-depths.csv"


def verified(name, url, expected, fetch):
    path = CACHE / Path(name).name
    missing = not path.exists()
    if missing and fetch:
        with urlopen(url, timeout=90) as response:
            content = response.read()
    else:
        content = path.read_bytes()
    if hashlib.sha256(content).hexdigest() != expected:
        raise ValueError(f"Unexpected digest for {name}")
    if missing:
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(content)
    return content


def parse(name, content):
    _, sep, t, y, x = TABLES[name]
    lines = content.decode("utf-8-sig").splitlines()
    if name != "Mexico/ElYousfi2022.txt":
        lines = lines[1:]
    for line in lines:
        if not line.strip():
            continue
        fields = line.split(sep)
        if name == "Costa_Rica/Xie2020.csv" and fields[y] == fields[x] == "-":
            continue  # Two source rows without resolved locations.
        year, lat, lon = int(float(fields[t])), float(fields[y]), float(fields[x])
        if name == "Cascadia/Michel2019.csv":
            lon = -lon  # Source reports degrees west as positive.
        if not (1900 <= year <= 2025 and -90 <= lat <= 90 and -180 <= lon <= 360):
            raise ValueError(f"Invalid slow-slip coordinates or year in {name}")
        yield {"year": year, "lat": lat, "lon": (lon + 180) % 360 - 180, "source": name}


def read(fetch=False):
    rows = []
    for name, (digest, *_) in TABLES.items():
        rows.extend(parse(name, verified(name, BASE + name, digest, fetch)))
    return rows


def footprint(fetch=False):
    data = verified(ARCHIVE, ARCHIVE_URL, ARCHIVE_SHA, fetch)
    with ZipFile(io.BytesIO(data)) as z:
        csv_text = z.read(MEMBER).decode("utf-8-sig")
    points = [{"lat": float(r["lat"]), "lon": float(r["long"]), "count": int(r["Count_SSEs"])}
              for r in csv.DictReader(io.StringIO(csv_text))]
    if len(points) != 800 or any(p["count"] < 0 for p in points):
        raise ValueError("Unexpected slow-slip footprint")
    return points


def distance(lat, lon, p):
    a, b = math.radians(lat), math.radians(p["lat"])
    d = math.radians(p["lon"] - lon)
    h = math.sin((b-a)/2)**2 + math.cos(a)*math.cos(b)*math.sin(d/2)**2
    return 12742 * math.asin(math.sqrt(min(1., max(0., h))))


def nearby(rows, lat, lon, radius_km=300., points=None):
    """All-years coverage check. No detection in a catalog is not zero slip."""
    if not (math.isfinite(lon) and -90 <= lat <= 90 and math.isfinite(radius_km) and radius_km >= 0):
        raise ValueError("Invalid search center or radius")
    events = [(distance(lat, lon, r), r["source"]) for r in rows]
    nearest, source = min(events, default=(None, None))
    out = {"records": sum(k <= radius_km for k, _ in events), "nearest_source": source,
           "nearest_record_km": None if nearest is None else round(nearest, 2),
           "inferred_only": "santa_cruz_2013" if (lat, lon) == (-12, 166) else None}
    if points is not None:
        all_points = [(distance(lat, lon, p), p["count"]) for p in points]
        positive = [k for k, n in all_points if n > 0]
        out.update(slab_points=sum(k <= radius_km for k, _ in all_points),
                   positive_slab_points=sum(k <= radius_km for k in positive),
                   nearest_positive_slab_point_km=round(min(positive), 2) if positive else None)
    return out


def summary(rows, points):
    return {"revision": REV, "catalog_doi": "10.5281/zenodo.11095805",
            "footprint_doi": "10.5281/zenodo.19592080", "footprint_years": [1994, 2023],
            "slab_points": len(points), "positive_slab_points": sum(p["count"] > 0 for p in points),
            "tables": len(TABLES), "records": len(rows),
            "years": [min(r["year"] for r in rows), max(r["year"] for r in rows)],
            "scope": "Raw geolocated reports may overlap. Slab points aggregate detections without dates.",
            "excluded_regional_evidence": {
                "santa_cruz_2013": "Hayes et al. infer possible adjacent aseismic slip from seismic data.",
                "tonga_2009_2013": "Mitsui et al. observed a GNSS transient with multiple possible causes (10.1038/s41598-020-80728-w)."
            }}


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--verify", action="store_true", help="require cached sources")
    fetch = not parser.parse_args().verify
    print(json.dumps(summary(read(fetch), footprint(fetch)), indent=2))
