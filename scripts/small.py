"""Fetch the earthquakes that data/ leaves out, and derive the two tables read
by research/soon: M4.0 to 4.7 from 1990, and M4.8 and above for 1973-1989.

    python3 scripts/small.py            # fetch what is missing, then derive
    python3 scripts/small.py --verify   # offline check of cached files
    python3 scripts/small.py --derive   # derive only

Kept apart from scripts/sources.py, which a frozen 2027 test records by digest.
Files go to .cache/sources, their digests to data/sources.json, and the derived
tables to .cache/soon/small.csv and .cache/soon/old.csv. Nothing after
2026-12-21 is requested.
"""

import csv
import json
import sys
import time
from datetime import datetime, timezone
from pathlib import Path
from urllib.error import HTTPError, URLError
from urllib.request import Request, urlopen

sys.path.insert(0, str(Path(__file__).resolve().parent))
from sources import CACHE, LEDGER, ROOT, comcat, digest, quarters  # noqa: E402

AGENT = "catalog-research/1.0"
#: First day that no file may reach, as in research/outlook/src/study.rs.
END = "2026-12-22"
#: Smallest magnitude kept, and the smallest already in data/.
LEAST, KNOWN = 4.0, 4.8
OUT = ROOT / ".cache" / "soon" / "small.csv"
OLD = ROOT / ".cache" / "soon" / "old.csv"
#: The record in data/ starts here. ComCat is global from 1973.
FIRST, START = 1973, "1990"
#: The service returns at most this many rows for one request.
LIMIT = 20000

RIGHTS = {"license": "U.S. public domain", "citation": "U.S. Geological Survey, doi:10.5066/F7MS3QZH"}
SOURCES = {
    "comcat_small": (
        [(f"m40_{tag}.csv", comcat(a, b, LEAST)) for tag, a, b in quarters(1990, 2014)],
        {"title": "ANSS ComCat, M4.0 and above, 1990-2014, all fields", **RIGHTS,
         "use": "Earthquakes below M4.8 as triggers and for background maps, exploratory"}),
    "comcat_small_2026": (
        [(f"m40_{tag}.csv", comcat(a, min(b, END), LEAST)) for tag, a, b in quarters(2026, 2026)],
        {"title": "ANSS ComCat, M4.0 and above, 2026-01-01 to 2026-12-21, all fields", **RIGHTS,
         "use": "Earthquakes below M4.8 for the 2026 rehearsal, exploratory. 2026 was already inspected."}),
    "comcat_old": (
        [(f"m48_{y}.csv", comcat(f"{y}-01-01", f"{y + 1}-01-01", KNOWN)) for y in range(FIRST, int(START))],
        {"title": "ANSS ComCat, M4.8 and above, 1973-1989, all fields", **RIGHTS,
         "use": "A longer record behind the background maps, exploratory"}),
}


def download(url, attempts=5):
    for i in range(attempts):
        try:
            with urlopen(Request(url, headers={"User-Agent": AGENT}), timeout=180) as response:
                return response.read()
        except (HTTPError, URLError, TimeoutError, ConnectionError) as error:
            if i + 1 == attempts:
                raise RuntimeError(f"{url}: {error}") from error
            time.sleep(5 * 2 ** i)


def fetch(name, book):
    files, info = SOURCES[name]
    folder = CACHE / name
    folder.mkdir(parents=True, exist_ok=True)
    known = book.get(name, {}).get("files", {})
    rows = {}
    for file, url in files:
        path = folder / file
        if not path.exists():
            body = download(url)
            lines = body.count(b"\n")
            if not body.startswith(b"time,latitude,longitude,depth,mag,") or lines > LIMIT:
                raise RuntimeError(f"{name}/{file}: unexpected answer of {lines} lines")
            aside = path.with_suffix(".part")
            aside.write_bytes(body)
            aside.rename(path)
            time.sleep(1)
        sha = digest(path)
        if file in known and known[file]["sha256"] != sha:
            raise RuntimeError(f"{name}/{file} differs from data/sources.json. Review it first.")
        retrieved = known.get(file, {}).get("retrieved_utc", datetime.now(timezone.utc).date().isoformat())
        rows[file] = {"url": url, "bytes": path.stat().st_size, "sha256": sha, "retrieved_utc": retrieved}
    book[name] = {**info, "files": dict(sorted(rows.items()))}
    print(f"{name}: {len(rows)} files, {sum(r['bytes'] for r in rows.values()) / 1e6:.1f} MB", flush=True)


def verify(book):
    bad = 0
    for name in SOURCES:
        for file, row in book.get(name, {}).get("files", {}).items():
            path = CACHE / name / file
            state = "missing" if not path.exists() else "ok" if digest(path) == row["sha256"] else "CHANGED"
            bad += state != "ok"
            if state != "ok":
                print(state, name, file)
    return bad


def rows(folder):
    for path in sorted((CACHE / folder).glob("m4*.csv")):
        with path.open(encoding="utf-8", newline="") as stream:
            yield from csv.DictReader(stream)


def derive():
    """Earthquakes of M4.0 to 4.7 that data/ does not hold, 1990 to 2026."""
    held = set()
    for name in ("history.csv", "catalog.csv", "confirm-2026.csv"):
        with (ROOT / "data" / name).open(encoding="utf-8", newline="") as stream:
            held.update(r["id"] for r in csv.DictReader(stream))
    out, seen, dropped = [], set(), 0
    for folder in ("comcat_small", "comcat_full", "comcat_small_2026"):
        for r in rows(folder):
            if r["id"] in seen or r["id"] in held or r["time"] >= END:
                continue
            seen.add(r["id"])
            if not r["mag"] or not LEAST <= float(r["mag"]) < KNOWN - 0.05:
                continue
            if not r["depth"] or not 0 <= float(r["depth"]) <= 700:
                dropped += 1
                continue
            out.append([r["id"], r["time"], r["latitude"], r["longitude"], r["depth"], r["mag"], r["magType"]])
    out.sort(key=lambda r: (r[1], r[0]))
    assert out and out[-1][1] < END
    OUT.parent.mkdir(parents=True, exist_ok=True)
    with OUT.open("w", encoding="utf-8", newline="") as stream:
        table = csv.writer(stream, lineterminator="\n")
        table.writerow(["id", "time", "latitude", "longitude", "depth", "mag", "mag_type"])
        table.writerows(out)
    years = {}
    for r in out:
        years[r[1][:4]] = years.get(r[1][:4], 0) + 1
    print(f"{OUT.relative_to(ROOT)}: {len(out):,} rows, {OUT.stat().st_size / 1e6:.1f} MB, "
          f"dropped {dropped} with missing or out-of-range depth, sha256 {digest(OUT)}")
    print(" ".join(f"{y}:{n}" for y, n in sorted(years.items())))


def derive_old():
    """M4.8 and above before the record in data/ starts, with its bounds."""
    out, seen, dropped = [], set(), 0
    for r in rows("comcat_old"):
        if r["id"] in seen or r["time"] >= START:
            continue
        seen.add(r["id"])
        if not r["mag"] or float(r["mag"]) < KNOWN:
            continue
        if not r["depth"] or not 0 <= float(r["depth"]) <= 700:
            dropped += 1
            continue
        out.append([r["id"], r["time"], r["latitude"], r["longitude"], r["depth"], r["mag"]])
    out.sort(key=lambda r: (r[1], r[0]))
    assert out and out[-1][1] < START
    OLD.parent.mkdir(parents=True, exist_ok=True)
    with OLD.open("w", encoding="utf-8", newline="") as stream:
        table = csv.writer(stream, lineterminator="\n")
        table.writerow(["id", "time", "latitude", "longitude", "depth", "mag"])
        table.writerows(out)
    years = {}
    for r in out:
        years[r[1][:4]] = years.get(r[1][:4], 0) + 1
    print(f"{OLD.relative_to(ROOT)}: {len(out):,} rows, {OLD.stat().st_size / 1e6:.1f} MB, "
          f"dropped {dropped} with missing or out-of-range depth, sha256 {digest(OLD)}")
    print(" ".join(f"{y}:{n}" for y, n in sorted(years.items())))


if __name__ == "__main__":
    book = json.loads(LEDGER.read_text("utf-8"))
    if "--verify" in sys.argv:
        sys.exit(1 if verify(book) else 0)
    if "--derive" not in sys.argv:
        for name in SOURCES:
            fetch(name, book)
            LEDGER.write_text(json.dumps(dict(sorted(book.items())), indent=1) + "\n", "utf-8")
    derive()
    derive_old()
