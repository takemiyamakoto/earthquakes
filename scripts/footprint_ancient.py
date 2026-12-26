"""Verify pre-1900 HazEL epicenters offline, or acquire a new snapshot with --refresh.

This channel measures the historical footprint of reported significant events.
Historical reporting and location quality vary widely. Keep it separate from
instrumental event counts and do not use it to infer a rate or a depth.
"""

import argparse
import csv
import hashlib
import io
import json
import time
from datetime import datetime, timezone
from pathlib import Path
from urllib.error import URLError
from urllib.parse import urlencode
from urllib.request import Request, urlopen

ROOT = Path(__file__).resolve().parents[1]
CACHE = ROOT / ".cache" / "footprint" / "ancient"
TABLE = ROOT / "data" / "footprint-ancient.csv"
META = ROOT / "data" / "footprint-ancient.meta.json"
FIELDS = ("year", "latitude", "longitude", "id")
FIRST, LAST = -2150, 1899
SIZE = 200  # HazEL's maximum itemsPerPage


def query(page):
    return "https://www.ngdc.noaa.gov/hazel/hazard-service/api/v1/earthquakes?" + urlencode({
        "minYear": FIRST, "maxYear": LAST, "itemsPerPage": SIZE, "page": page,
    })


def download(page):
    request = Request(query(page), headers={"User-Agent": "seismic-atlas-reproduction/1.0"})
    for attempt in range(4):
        try:
            with urlopen(request, timeout=60) as response:
                return response.read()
        except (URLError, TimeoutError, ConnectionError):
            if attempt == 3:
                raise
            time.sleep(2 ** attempt)


def validate(year, event):
    if type(year) is not int or year == 0 or not FIRST <= year <= LAST:
        raise ValueError(f"Unexpected historical year for {event}")
    if type(event) is not int or event <= 0:
        raise ValueError("Missing or invalid HazEL ID")


def render(rows):
    stream = io.StringIO(newline="")
    writer = csv.writer(stream, lineterminator="\n")
    writer.writerow(FIELDS)
    seen = set()
    for year, lat, lon, event in sorted(rows, key=lambda row: (row[0], row[3])):
        validate(year, event)
        if event in seen or not -90 <= lat <= 90 or not -180 <= lon <= 180:
            raise ValueError(f"Duplicate HazEL ID or invalid epicenter for {event}")
        seen.add(event)
        writer.writerow([year, lat, lon, event])
    return stream.getvalue().encode("utf-8")


def derive(fetch):
    rows, sources, seen = [], [], set()
    page = pages = 1
    while page <= pages:
        raw = fetch(page)
        data = json.loads(raw)
        if page == 1:
            total = data["totalItems"]
            pages = (total + SIZE - 1) // SIZE
        if (data["page"] != page or data["totalPages"] != pages or data["totalItems"] != total
                or data["itemsPerPage"] != SIZE or len(data["items"]) != min(SIZE, total - len(seen))):
            raise ValueError(f"Incomplete or changing HazEL response on page {page}")
        for item in data["items"]:
            year, lat, lon, event = (item.get(key) for key in FIELDS)
            validate(year, event)
            if event in seen:
                raise ValueError(f"Repeated HazEL ID {event} during pagination")
            seen.add(event)
            if lat is not None and lon is not None:
                rows.append((year, float(lat), float(lon), event))
        sources.append({"url": query(page), "sha256": hashlib.sha256(raw).hexdigest()})
        page += 1
    if not rows or len(seen) != total:
        raise ValueError("Missing historical records")
    return rows, sources, total


def metadata(rows, body, date, sources, total):
    years = [row[0] for row in rows]
    return {
        "source": "National Geophysical Data Center / World Data Service (NGDC/WDS), NCEI/WDS Global Significant Earthquake Database, NOAA National Centers for Environmental Information",
        "doi": "https://doi.org/10.7289/V5TD9V7K",
        "retrieved_utc": date,
        "access": "Unrestricted access. Cite the database, DOI and access date. NOAA provides no warranty.",
        "selection": "All significant earthquakes with coordinates in HazEL from 2150 BCE through 1899 CE. Negative years are BCE. Keep distinct HazEL IDs even at coincident locations.",
        "limits": "Selected by reported impacts, size, intensity or tsunami generation. Reporting is incomplete and depends on time, population and place. Historical epicenters are estimates.",
        "sha256": hashlib.sha256(body).hexdigest(),
        "records": total,
        "missing_coordinates": total - len(rows),
        "events": len(rows),
        "first_year": min(years),
        "last_year": max(years),
        "bce": sum(year < 0 for year in years),
        "pages": sources,
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--refresh", action="store_true", help="Download and replace the historical snapshot")
    mode.add_argument("--verify", action="store_true", help="Verify locally, also checking cached pages if present")
    args = parser.parse_args()
    if args.refresh:
        # Check pagination and the historical cutoff before retaining any source.
        raw = {}

        def fetch(page):
            raw[page] = download(page)
            return raw[page]

        rows, sources, total = derive(fetch)
        body = render(rows)
        info = metadata(rows, body, datetime.now(timezone.utc).date().isoformat(), sources, total)
        CACHE.mkdir(parents=True, exist_ok=True)
        for page, content in raw.items():
            (CACHE / f"{page}.json").write_bytes(content)
        TABLE.write_bytes(body)
        META.write_text(json.dumps(info, indent=2) + "\n", encoding="utf-8")
    else:
        info = json.loads(META.read_text(encoding="utf-8"))
        body = TABLE.read_bytes()
        if (CACHE / "1.json").exists():
            rows, sources, total = derive(lambda page: (CACHE / f"{page}.json").read_bytes())
        else:
            reader = csv.reader(io.StringIO(body.decode("utf-8")), strict=True)
            next(reader)
            rows = [(int(y), float(a), float(b), int(i)) for y, a, b, i in reader]
            sources, total = info["pages"], info["records"]
        if render(rows) != body or metadata(rows, body, info["retrieved_utc"], sources, total) != info:
            raise ValueError("Historical catalog differs from the recorded snapshot")
    print(f"{info['events']:,} epicenters from {info['first_year']} to {info['last_year']}, "
          f"{info['missing_coordinates']} omitted. SHA-256 {info['sha256']}")


if __name__ == "__main__":
    main()
