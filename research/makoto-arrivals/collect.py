"""Ask USGS for every version of the 2026 reports, one earthquake at a time.

Only origins are kept, in .cache/makoto-arrivals/v1/histories.jsonl. The run can
be stopped and started again. Earthquakes after 21 December 2026 are refused.
"""

import csv
import json
import random
import time
from datetime import datetime, timezone
from pathlib import Path
from urllib.error import HTTPError, URLError
from urllib.parse import urlencode
from urllib.request import urlopen

ROOT = Path(__file__).resolve().parents[2]
TMP = ROOT / ".cache/makoto-arrivals/v1"
KEPT = TMP / "histories.jsonl"
URL = "https://earthquake.usgs.gov/fdsnws/event/1/query?"
TABLES = ("data/confirm-2026.csv", ".cache/soon/small.csv")
START, END = "2026-01-01", "2026-12-22"
ALL_FROM, SAMPLES, SEED = 4.8, ((4.5, 4.8, 600), (4.0, 4.5, 800)), 9
SPACING = 1.0
FIELDS = ("eventtime", "latitude", "longitude", "depth", "magnitude", "review-status")


def table():
    """Identifier, time and magnitude of every M4+ report of the period."""
    out = {}
    for name in TABLES:
        with (ROOT / name).open() as f:
            for r in csv.DictReader(f):
                if START <= r["time"] < END and float(r["mag"]) >= 4:
                    assert r["id"] not in out
                    out[r["id"]] = (r["time"], float(r["mag"]))
    return out


def wanted():
    """Every report of M4.8 or more, then samples of the smaller ones."""
    rows = table()
    out = sorted((k for k, v in rows.items() if v[1] >= ALL_FROM - 1e-9), key=lambda k: (-rows[k][1], k))
    for low, high, size in SAMPLES:
        near = sorted(k for k, v in rows.items() if low - 1e-9 <= v[1] < high - 1e-9)
        out += sorted(random.Random(SEED).sample(near, size))
    return out


def ask(**query):
    """One request. Pauses for minutes, not seconds, when USGS asks for less."""
    for wait in (120, 300, 600, 900, None):
        try:
            with urlopen(URL + urlencode(dict(format="geojson", **query)), timeout=60) as r:
                return json.load(r)
        except HTTPError as e:
            if e.code in (404, 409, 204):
                return dict(missing=e.code)
            if e.code in (400, 403) or wait is None:
                raise
            print("HTTP", e.code, "pausing", wait, "s", flush=True)
            time.sleep(wait)
        except (URLError, TimeoutError, ConnectionError, json.JSONDecodeError) as e:
            if wait is None:
                raise
            print(type(e).__name__, "pausing", 20, "s", flush=True)
            time.sleep(20)


def history(key):
    got = ask(eventid=key, includesuperseded="true")
    if "missing" in got:
        return dict(id=key, **got)
    p = got["properties"]
    at = datetime.fromtimestamp(p["time"] / 1000, timezone.utc).isoformat()
    assert START <= at < END, (key, at)
    origins = [
        dict(
            source=q["source"], code=q["code"], status=q["status"], weight=q["preferredWeight"],
            index=q["indexTime"], update=q["updateTime"], **{k: q["properties"].get(k) for k in FIELDS},
        )
        for q in p["products"].get("origin", [])
    ]
    return dict(id=key, time=p["time"], mag=p["mag"], status=p["status"], origins=origins)


def main():
    TMP.mkdir(parents=True, exist_ok=True)
    done = set()
    if KEPT.exists():
        done = {json.loads(line)["id"] for line in KEPT.read_text().splitlines()}
    # USGS keeps no history of deleted reports, only when they were last changed.
    gone = ask(starttime=START, endtime=END, minmagnitude=5, includedeleted="only")
    (TMP / "deleted.json").write_text(json.dumps(gone["features"], indent=1) + "\n")
    todo = [k for k in wanted() if k not in done]
    print(len(done), "kept,", len(todo), "to ask", flush=True)
    began = time.time()
    for n, key in enumerate(todo, 1):
        at = time.time()
        r = history(key)
        with KEPT.open("a") as f:
            f.write(json.dumps(r) + "\n")
        if n % 250 == 0:
            print(n, "of", len(todo), round(time.time() - began), "s", flush=True)
        time.sleep(max(0, SPACING - (time.time() - at)))
    print("finished", round(time.time() - began), "s", flush=True)


if __name__ == "__main__":
    main()
