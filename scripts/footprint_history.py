"""Acquire worldwide M4+ ComCat earthquakes for the pre-2024 location prior.

    python3 scripts/footprint_history.py            # fetch missing inputs and derive
    python3 scripts/footprint_history.py --verify   # check locally, without USGS

The public metadata pins the inputs and table. Older events with no reported
depth still have a location. Coverage changes substantially over time. Use
--record only to adopt a reviewed change to the published snapshot.
"""

import argparse
import csv
import hashlib
import io
import json
import math
import time
from concurrent.futures import ThreadPoolExecutor
from datetime import datetime, timezone
from pathlib import Path
from tempfile import NamedTemporaryFile
from urllib.error import HTTPError, URLError
from urllib.parse import quote
from urllib.request import Request, urlopen

ROOT = Path(__file__).resolve().parents[1]
CACHE = ROOT / ".cache" / "footprint"
META = ROOT / "data" / "footprint-history.meta.json"
FIELDS = ("time", "latitude", "longitude", "depth", "mag", "id")
END = "2023-12-31T23:59:59.999"
LIMIT = 20_000
TEMPLATE = ("https://earthquake.usgs.gov/fdsnws/event/1/query?format=csv"
            "&starttime={start}&endtime={end}&minmagnitude=4.0&eventtype=earthquake&orderby=time-asc")


def intervals():
    """Sparse early years, then shorter queries to stay below the service limit."""
    years = [1, *range(1900, 1960, 10), *range(1960, 1991)]
    for year, stop in zip(years, years[1:]):
        yield f"m40_{year:04d}-{stop - 1}.csv", f"{year:04d}-01-01", f"{stop}-01-01"
    for year in range(1990, 2024):
        for q, month in enumerate((1, 4, 7, 10), 1):
            stop = f"{year + 1}-01-01" if q == 4 else f"{year}-{month + 3:02d}-01"
            yield f"m40_{year}q{q}.csv", f"{year}-{month:02d}-01", min(stop, END)


def query(start, stop):
    if not "0001-01-01" <= start < stop <= END:
        raise ValueError("Outside the training period")
    return TEMPLATE.format(start=quote(start), end=quote(stop))


def save(path, body):
    path.parent.mkdir(parents=True, exist_ok=True)
    with NamedTemporaryFile(dir=path.parent, delete=False) as temp:
        temp.write(body)
    if path == META:
        Path(temp.name).chmod(0o644)
    Path(temp.name).replace(path)


def download(url):
    for attempt in range(4):
        try:
            request = Request(url, headers={"User-Agent": "seismic-atlas-reproduction/1.0"})
            with urlopen(request, timeout=120) as response:
                body = response.read()
            if not body.startswith(b"time,latitude,longitude,depth,mag,") or not body.endswith(b"\n"):
                raise ValueError(f"{url} returned incomplete CSV")
            if not 1 < body.count(b"\n") <= LIMIT:
                raise ValueError(f"{url} empty or reached the USGS row limit")
            return body
        except (URLError, TimeoutError, ConnectionError) as error:
            if attempt == 3 or isinstance(error, HTTPError) and error.code == 400:
                raise RuntimeError(f"{url} failed: {error}") from error
            time.sleep(2 ** (attempt + 1))


def acquire(interval, known, shared, offline):
    name, start, stop = interval
    folder = "comcat_small" if start < "2015" else "comcat_full"
    local = ROOT / ".cache" / "sources" / folder / name
    path = CACHE / "raw" / name
    previous = known.get(name, {})
    expected = previous.get("sha256")
    # The existing archive ends its last quarter at 2024-01-01 inclusive.
    # Use our own strictly bounded request for that quarter, even on a new clone.
    if not path.exists() and start >= "1990" and stop != END and local.exists():
        path = local
        archived = shared[folder]["files"][name]
        previous = previous or archived
        expected = expected or archived["sha256"]
    if path.exists():
        body = path.read_bytes()
    elif offline:
        raise FileNotFoundError(path)
    else:
        body = download(query(start, stop))
    digest = hashlib.sha256(body).hexdigest()
    if expected and digest != expected:
        raise ValueError(f"{name} differs from its SHA-256. Review the ComCat changes first.")
    if not path.exists():
        save(path, body)
    date = previous.get("retrieved_utc")
    if not date:
        date = datetime.fromtimestamp(path.stat().st_mtime, timezone.utc).date().isoformat()
    return path, {"sha256": digest, "retrieved_utc": date}


def records(stream, start, stop):
    reader = csv.DictReader(stream, strict=True)
    if not set(FIELDS + ("type",)).issubset(reader.fieldnames or ()):
        raise ValueError(f"{start} unexpected ComCat header")
    edge = stop + ("Z" if stop == END else "T00:00:00.000Z")
    count = 0
    for row in reader:
        count += 1
        if None in row or None in row.values() or row["type"] != "earthquake":
            raise ValueError(f"{start} invalid ComCat record")
        t = row["time"]
        # USGS includes the end instant. Count midnight in the following slice.
        if t == edge and stop != END:
            continue
        if not start <= t <= edge or datetime.fromisoformat(t[:-1]).isoformat(timespec="milliseconds") + "Z" != t:
            raise ValueError(f"Unexpected origin time {t}")
        lat, lon, mag = (float(row[k]) for k in ("latitude", "longitude", "mag"))
        if not row["id"] or not -90 <= lat <= 90 or not -180 <= lon <= 180 or not math.isfinite(mag):
            raise ValueError(f"Invalid event at {t}")
        if row["depth"] and not math.isfinite(float(row["depth"])):
            raise ValueError(f"Invalid depth at {t}")
        if mag >= 4:
            yield tuple(row[k] for k in FIELDS)
    if not 0 < count < LIMIT:
        raise ValueError(f"{start} empty response or USGS row limit reached")


def derive(files):
    seen = set()
    stream = io.StringIO(newline="")
    writer = csv.writer(stream, lineterminator="\n")
    writer.writerow(FIELDS)
    counts = {}
    first = last = None
    missing = duplicates = 0
    for (_, start, stop), (path, _) in files:
        with path.open(encoding="utf-8", newline="") as source:
            for row in sorted(records(source, start, stop), key=lambda r: (r[0], r[-1])):
                if row[-1] in seen:
                    duplicates += 1
                    continue
                seen.add(row[-1])
                writer.writerow(row)
                first = first or row[0]
                last = row[0]
                missing += not row[3]
                year = last[:4]
                counts[year] = counts.get(year, 0) + 1
    body = stream.getvalue().encode("utf-8")
    info = {
        "source": "U.S. Geological Survey, ANSS ComCat, doi:10.5066/F7MS3QZH",
        "license": "U.S. public domain",
        "query_template": TEMPLATE,
        "period_utc": ["0001-01-01T00:00:00.000Z", END + "Z"],
        "intervals": "From January 1 of the first named year through the start of the next interval, then calendar quarters. The last ends at the period cutoff.",
        "selection": "Worldwide earthquakes of reported magnitude 4.0 or above. Keep one row per event ID. Depth in km may be blank. Historical coverage varies by time and place.",
        "sha256": hashlib.sha256(body).hexdigest(),
        "events": len(seen),
        "first": first,
        "last": last,
        "missing_depth": missing,
        "duplicate_ids": duplicates,
        "annual_counts": counts,
        "files": {name: item for (name, _, _), (_, item) in files},
    }
    return body, info


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--verify", action="store_true", help="Verify cached sources and table offline")
    mode.add_argument("--record", action="store_true", help="Record new metadata for reviewed input changes")
    args = parser.parse_args()
    old = {} if args.record else json.loads(META.read_text(encoding="utf-8"))
    shared = json.loads((ROOT / "data" / "sources.json").read_text(encoding="utf-8"))
    spans = list(intervals())
    with ThreadPoolExecutor(max_workers=3) as pool:
        files = list(zip(spans, pool.map(lambda s: acquire(s, old.get("files", {}), shared, args.verify), spans)))
    body, info = derive(files)
    output = CACHE / "history.csv"
    if not args.record and info != old:
        raise ValueError("Archive does not match the pinned metadata")
    if args.verify:
        if output.read_bytes() != body:
            raise ValueError("Derived archive differs from history.csv")
    else:
        save(output, body)
        if args.record:
            save(META, (json.dumps(info, indent=1) + "\n").encode("utf-8"))
    print(f"{info['events']:,} events from {info['first']} to {info['last']}, "
          f"{info['missing_depth']:,} without depth. SHA-256 {info['sha256']}")


if __name__ == "__main__":
    main()
