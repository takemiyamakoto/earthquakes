"""Verify the local ComCat snapshot offline, or replace it with --refresh."""

import argparse
import csv
import hashlib
import io
import json
import re
from collections import Counter
from datetime import datetime, timezone
from pathlib import Path
from urllib.parse import urlencode
from urllib.request import urlopen

DATA = Path(__file__).resolve().parents[1] / "data"
CATALOG = DATA / "catalog.csv"
MANIFEST = DATA / "catalog.meta.json"
YEARS = range(2015, 2026)
MIN_MAG = 4.8
FIELDS = ("id", "time", "latitude", "longitude", "depth", "mag", "place")


def query(year):
    params = urlencode({
        "format": "csv",
        "starttime": f"{year}-01-01",
        "endtime": f"{year + 1}-01-01",
        "minmagnitude": MIN_MAG,
        "eventtype": "earthquake",
        "orderby": "time-asc",
    })
    return "https://earthquake.usgs.gov/fdsnws/event/1/query?" + params


def annual_rows(stream, year):
    reader = csv.DictReader(stream, strict=True)
    if not set(FIELDS + ("type",)).issubset(reader.fieldnames or ()):
        raise ValueError(f"{year}: unexpected ComCat CSV header")
    rows = []
    for row in reader:
        if None in row or None in row.values() or row["type"] != "earthquake":
            raise ValueError(f"{year}: malformed or non-earthquake record")
        # ComCat includes both endpoints. Assign midnight to the next year.
        if row["time"] == f"{year + 1}-01-01T00:00:00.000Z":
            continue
        if not row["time"].startswith(f"{year}-"):
            raise ValueError(f"{year}: unexpected origin time {row['time']}")
        rows.append({key: row[key] for key in FIELDS})
    if not 0 < len(rows) < 20_000:
        raise ValueError(f"{year}: empty response or ComCat query limit reached")
    return rows


def validate(row):
    if set(row) != set(FIELDS) or not all(row.values()):
        raise ValueError(f"Incomplete record: {row}")
    if not re.fullmatch(r"[A-Za-z0-9][A-Za-z0-9_-]*", row["id"]):
        raise ValueError(f"Invalid event ID: {row['id']}")
    if not row["place"].isprintable() or row["place"].lstrip().startswith(("=", "+", "-", "@")):
        raise ValueError(f"Invalid place for {row['id']}")
    origin = datetime.strptime(row["time"], "%Y-%m-%dT%H:%M:%S.%fZ")
    if origin.year not in YEARS or origin.isoformat(timespec="milliseconds") + "Z" != row["time"]:
        raise ValueError(f"Invalid origin time for {row['id']}")
    for field, low, high in (
        ("latitude", -90, 90), ("longitude", -180, 180),
        ("depth", 0, 700), ("mag", MIN_MAG, 10),
    ):
        number = row[field]
        if not re.fullmatch(r"-?[0-9]+(?:\.[0-9]+)?", number) or not low <= float(number) <= high:
            raise ValueError(f"Invalid {field} for {row['id']}: {number}")


def render(rows):
    ids = set()
    for row in rows:
        validate(row)
        if row["id"] in ids:
            raise ValueError(f"Duplicate ComCat ID: {row['id']}")
        ids.add(row["id"])
    stream = io.StringIO(newline="")
    writer = csv.DictWriter(stream, fieldnames=FIELDS, lineterminator="\n")
    writer.writeheader()
    writer.writerows(sorted(rows, key=lambda r: (r["time"], r["id"])))
    return stream.getvalue().encode("utf-8")


def metadata(rows, content, date):
    counts = Counter(row["time"][:4] for row in rows)
    if set(counts) != {str(year) for year in YEARS}:
        raise ValueError("Missing one or more years in the catalog")
    return {
        "source": "U.S. Geological Survey, ANSS Comprehensive Earthquake Catalog",
        "retrieved_utc": date,
        "sha256": hashlib.sha256(content).hexdigest(),
        "events": len(rows),
        "annual_counts": dict(sorted(counts.items())),
        "queries": [query(year) for year in YEARS],
    }


def refresh():
    rows = []
    for year in YEARS:
        with urlopen(query(year), timeout=60) as response:
            events = annual_rows(io.TextIOWrapper(response, encoding="utf-8", newline=""), year)
        print(year, len(events))
        rows.extend(events)
    content = render(rows)
    info = metadata(rows, content, datetime.now(timezone.utc).date().isoformat())
    # Do not replace the previous snapshot until every year has been validated.
    CATALOG.write_bytes(content)
    MANIFEST.write_text(json.dumps(info, indent=2) + "\n", encoding="utf-8")


def verify():
    info = json.loads(MANIFEST.read_text(encoding="utf-8"))
    content = CATALOG.read_bytes()
    rows = list(csv.DictReader(io.StringIO(content.decode("utf-8")), strict=True))
    if render(rows) != content or metadata(rows, content, info["retrieved_utc"]) != info:
        raise ValueError("Catalog content, ordering or metadata differs from the snapshot")
    print(f"{len(rows):,} events verified, SHA-256 {info['sha256']}")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--refresh", action="store_true", help="Download all years from USGS")
    if parser.parse_args().refresh:
        refresh()
    verify()
