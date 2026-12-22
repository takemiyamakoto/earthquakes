"""Fetch third-party inputs into the ignored .cache/sources directory.

Every file is described in data/sources.json with its license, citation and
SHA-256. A fetch that no longer matches a recorded digest stops with an error,
because live services can revise their holdings. Pass --accept to record a new
digest after reviewing the change.

    python3 scripts/sources.py                 # everything except the reserved year
    python3 scripts/sources.py slab2 gcmt      # selected sources
    python3 scripts/sources.py --verify        # offline check of cached files
"""

import argparse
import hashlib
import json
import sys
import time
from concurrent.futures import ThreadPoolExecutor
from datetime import date, datetime, timezone
from pathlib import Path
from urllib.error import HTTPError, URLError
from urllib.parse import urlencode
from urllib.request import Request, urlopen

ROOT = Path(__file__).resolve().parents[1]
CACHE = ROOT / ".cache" / "sources"
LEDGER = ROOT / "data" / "sources.json"
AGENT = "seismic-atlas-reproduction/1.0"

SLAB_ITEM = "https://www.sciencebase.gov/catalog/items?" + urlencode({
    "parentId": "5aa1b00ee4b0b1c392e86467", "format": "json", "max": 50, "fields": "title,files"})


def comcat(start, end, minimum):
    return "https://earthquake.usgs.gov/fdsnws/event/1/query?" + urlencode({
        "format": "csv", "starttime": start, "endtime": end, "minmagnitude": minimum,
        "eventtype": "earthquake", "orderby": "time-asc"})


def quarters(first, last):
    for year in range(first, last + 1):
        for i, month in enumerate((1, 4, 7, 10)):
            stop = f"{year + (i == 3)}-{(4, 7, 10, 1)[i]:02d}-01"
            yield f"{year}q{i + 1}", f"{year}-{month:02d}-01", stop


def stations(**params):
    return "https://service.iris.edu/fdsnws/station/1/query?" + urlencode({
        "level": "station", "format": "text", **params})


# name -> (list of (filename, url), description of rights and use)
SOURCES = {
    "comcat_full": (
        [(f"m40_{tag}.csv", comcat(a, b, 4.0)) for tag, a, b in quarters(2015, 2025)],
        {"title": "ANSS ComCat, M4.0 and above, 2015-2025, all fields",
         "license": "U.S. public domain",
         "citation": "U.S. Geological Survey, doi:10.5066/F7MS3QZH",
         "use": "Magnitude of completeness, depth uncertainty, fixed depths"}),
    "comcat_history": (
        [(f"m48_{y}.csv", comcat(f"{y}-01-01", f"{y + 1}-01-01", 4.8)) for y in range(1990, 2015)],
        {"title": "ANSS ComCat, M4.8 and above, 1990-2014",
         "license": "U.S. public domain",
         "citation": "U.S. Geological Survey, doi:10.5066/F7MS3QZH",
         "use": "Retrospective replication on years this project had not used"}),
    "antarctic_catalog": (
        [("catalog.csv", "https://zenodo.org/api/records/10710522/files/Antarctic_cat_zenodo.csv/content"),
         ("networks.xlsx", "https://zenodo.org/api/records/10710522/files/Networks%20Antarctica.xlsx/content")],
        {"title": "(Re)Discovering the seismicity of Antarctica, 2000-2020",
         "license": "CC BY 4.0",
         "citation": "Pena Castro et al., doi:10.5281/zenodo.10710522 and doi:10.1785/0220240076",
         "use": "Antarctic events of mixed origin, M -1 to 4.5"}),
    "antarctic_stations": (
        [("stations.txt", stations(maxlatitude=-60, channel="BHZ,HHZ,SHZ,EHZ,LHZ"))],
        {"title": "Seismic stations south of 60 S", "license": "Open metadata",
         "citation": "EarthScope Data Services, FDSN station service",
         "use": "Antarctic detection model"}),
    "stations": (
        [("stations.txt", stations(channel="BHZ,HHZ"))],
        {"title": "Broadband stations known to EarthScope", "license": "Open metadata",
         "citation": "EarthScope Data Services, FDSN station service",
         "use": "Station coverage layer. Omits networks that do not share metadata there."}),
    "slab2": (
        [("items.json", SLAB_ITEM)],
        {"title": "Slab2, a comprehensive subduction zone geometry model",
         "license": "U.S. public domain",
         "citation": "Hayes et al. (2018), doi:10.5066/F7PV6JNV and doi:10.1126/science.aat4723",
         "use": "Independent comparison only. Never a training input."}),
    "gcmt": (
        [("jan76_dec20.ndk", "https://www.ldeo.columbia.edu/~gcmt/projects/CMT/catalog/jan76_dec20.ndk")],
        {"title": "Global CMT catalog, 1976-2020",
         "license": "Free for research with citation. Only derived statistics are redistributed.",
         "citation": "Dziewonski et al. (1981); Ekstrom et al. (2012), doi:10.1016/j.pepi.2012.04.002",
         "use": "Independent comparison of nodal planes with sheet normals"}),
    "antarctic_lithosphere": (
        [("Lithosphere_Model_Geotif.zip",
          "https://zenodo.org/api/records/11516434/files/Lithosphere_Model_Geotif.zip/content")],
        {"title": "Antarctic lithosphere model, temperature and viscosity from ANT-20 and gravity",
         "license": "CC BY 4.0",
         "citation": "Li et al. (2025), doi:10.5281/zenodo.11516434 and doi:10.1029/2024JB029677",
         "use": "Independent proxy for lithospheric strength. Never a training input."}),
    "antarctic_bed": (
        [("bed.dods", "https://www.ngdc.noaa.gov/thredds/dodsC/global/ETOPO2022/60s/60s_bed_elev_netcdf/"
                      "ETOPO_2022_v1_60s_N90W180_bed.nc.dods?z%5B2:5:1802%5D%5B2:5:21597%5D")],
        {"title": "ETOPO 2022 bedrock elevation, 5 arc-minute subset south of 60 S",
         "license": "U.S. public domain",
         "citation": "NOAA NCEI (2022), doi:10.25921/fd45-gt74",
         "use": "Subglacial topography for display and comparison"}),
}

# Reserved for the confirmatory test. scripts/confirm.py fetches it only after
# checking that the frozen protocol digest matches the code on disk.
RESERVED = {
    "comcat_2026": (
        [("m48_2026.csv", comcat("2026-01-01", "2026-12-22", 4.8))],
        {"title": "ANSS ComCat, M4.8 and above, 2026-01-01 to 2026-12-21",
         "license": "U.S. public domain",
         "citation": "U.S. Geological Survey, doi:10.5066/F7MS3QZH",
         "use": "Confirmatory test. Never used for development."}),
}


def download(url, attempts=4):
    for i in range(attempts):
        try:
            with urlopen(Request(url, headers={"User-Agent": AGENT}), timeout=120) as response:
                return response.read()
        except (HTTPError, URLError, TimeoutError, ConnectionError) as error:
            if i + 1 == attempts:
                raise RuntimeError(f"{url}: {error}") from error
            time.sleep(3 * 2 ** i)


def ledger():
    return json.loads(LEDGER.read_text("utf-8")) if LEDGER.exists() else {}


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def fetch(name, spec, book, accept):
    files, info = spec
    folder = CACHE / name
    folder.mkdir(parents=True, exist_ok=True)
    known = book.get(name, {}).get("files", {})
    if name == "slab2":
        index = folder / "items.json"
        if not index.exists():
            index.write_bytes(download(files[0][1]))
        items = json.loads(index.read_bytes())["items"]
        files = files + [(f["name"], f["url"]) for i in items for f in i["files"]
                         if "_dep_" in f["name"] and f["name"].endswith(".xyz")]

    def one(entry):
        file, url = entry
        path = folder / file
        if not path.exists():
            path.write_bytes(download(url))
        sha = digest(path)
        if file in known and known[file]["sha256"] != sha and not accept:
            raise RuntimeError(f"{name}/{file} differs from data/sources.json. Review, then use --accept.")
        retrieved = known.get(file, {}).get("retrieved_utc", datetime.now(timezone.utc).date().isoformat())
        return file, {"url": url, "bytes": path.stat().st_size, "sha256": sha, "retrieved_utc": retrieved}

    with ThreadPoolExecutor(4) as pool:
        rows = dict(pool.map(one, files))
    book[name] = {**info, "files": dict(sorted(rows.items()))}
    print(f"{name}: {len(rows)} files, {sum(r['bytes'] for r in rows.values()) / 1e6:.1f} MB", flush=True)


def verify(book):
    bad = 0
    for name, entry in book.items():
        for file, row in entry["files"].items():
            path = CACHE / name / file
            state = "missing" if not path.exists() else "ok" if digest(path) == row["sha256"] else "CHANGED"
            bad += state == "CHANGED"
            if state != "ok":
                print(state, name, file)
    return bad


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("names", nargs="*")
    parser.add_argument("--accept", action="store_true")
    parser.add_argument("--verify", action="store_true")
    args = parser.parse_args()
    if args.verify:
        sys.exit(1 if verify(ledger()) else 0)
    book = ledger()
    failed = []
    for name in args.names or SOURCES:
        if name in RESERVED:
            sys.exit(f"{name} is reserved. Use scripts/confirm.py after freezing the protocol.")
        try:
            fetch(name, SOURCES[name], book, args.accept)
            LEDGER.write_text(json.dumps(dict(sorted(book.items())), indent=1) + "\n", "utf-8")
        except RuntimeError as error:
            failed.append(name)
            print("FAILED", error, file=sys.stderr, flush=True)
    sys.exit(1 if failed else 0)
