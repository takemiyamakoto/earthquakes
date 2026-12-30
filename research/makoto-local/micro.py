"""Fetch and verify local ComCat M3.0–3.99 history, time-bounded on both ends."""

from pathlib import Path
from datetime import date, datetime, timezone, timedelta
from urllib.request import Request, urlopen
from urllib.parse import urlencode
import csv
import io
import hashlib
import time
import json
import sys

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
RAW = ROOT / ".cache/makoto-local/v1/raw"
LEDGER = HERE / "sources.json"
END = date(2026, 12, 22)


def sha(s):
    return hashlib.sha256(s).hexdigest()


def exact(path, data):
    if path.exists():
        if path.read_bytes() != data:
            raise ValueError("different: " + str(path))
    else:
        with path.open("xb") as f:
            f.write(data)


def query(a, b):
    if not (date(1990, 1, 1) <= a < b <= END):
        raise ValueError("date bounds")
    return "https://earthquake.usgs.gov/fdsnws/event/1/query?" + urlencode(
        dict(
            format="csv",
            starttime=str(a),
            endtime=str(b - timedelta(days=1)) + "T23:59:59.999",
            minmagnitude="3.0",
            maxmagnitude="3.99",
            eventtype="earthquake",
            orderby="time-asc",
        )
    )


def fetch(url):
    for i in range(5):
        try:
            with urlopen(
                Request(
                    url,
                    headers={
                        "User-Agent": "Seismic-Atlas/1.0 (historical catalog research)"
                    },
                ),
                timeout=75,
            ) as res:
                body = res.read()
                if body.startswith(b"time,latitude,longitude,depth,mag,"):
                    return body
                raise ValueError("unexpected header")
        except Exception as e:
            if getattr(e, "code", 0) == 400 and b"20000" in e.read():
                return None
            if i == 4:
                raise
            time.sleep(3 * (i + 1))


def part(a, b, mode, ledger):
    url = query(a, b)
    name = str(a) + "-" + str(b) + ".csv"
    path = RAW / name
    stamp = RAW / (name + ".json")
    if (mode == "check" and name not in ledger) or (
        path.with_suffix(".split")
    ).exists():
        body = None
    elif not path.exists():
        if mode != "fetch":
            raise FileNotFoundError(name)
        time.sleep(0.7)
        body = fetch(url)
        if body and body.count(b"\n") > 20000:
            body = None
        if body:
            entry = dict(
                start=str(a),
                stopExclusive=str(b),
                url=url,
                sha256=sha(body),
                rows=body.count(b"\n") - 1,
                retrieved=datetime.now(timezone.utc).isoformat(),
            )
            if name in ledger and ledger[name]["sha256"] != entry["sha256"]:
                raise ValueError(("catalog revision", name))
            exact(stamp, json.dumps(ledger.get(name, entry)).encode())
            exact(path, body)
    else:
        body = path.read_bytes()
    if body is None:
        if (b - a).days < 2:
            raise ValueError("missing day")
        if mode == "fetch":
            exact(path.with_suffix(".split"), b"")
        c = a + timedelta(days=(b - a).days // 2)
        yield from part(a, c, mode, ledger)
        yield from part(c, b, mode, ledger)
        return
    e = ledger[name] if name in ledger else json.loads(stamp.read_text())
    assert (
        url == e["url"]
        and e["sha256"] == sha(body)
        and e["rows"] == body.count(b"\n") - 1
    )
    for row in csv.DictReader(io.StringIO(body.decode())):
        if not (
            str(a) <= row["time"] < str(b)
            and -90 <= float(row["latitude"]) <= 90
            and -180 <= float(row["longitude"]) <= 180
        ):
            raise ValueError(name)
    print(name, e["rows"], flush=True)
    yield name, e


def main(mode):
    if mode not in ("check", "fetch"):
        raise ValueError(mode)
    if mode == "fetch":
        RAW.mkdir(parents=True, exist_ok=True)
    book = json.loads(LEDGER.read_text())["files"] if LEDGER.exists() else {}
    entries = {}
    for y in range(1990, 2027):
        for m in (1, 4, 7, 10):
            entries.update(
                part(
                    date(y, m, 1),
                    min(END, date(y + (m == 10), m + 3 if m != 10 else 1, 1)),
                    mode,
                    book,
                )
            )
    manifest = dict(
        source="USGS ANSS Comprehensive Earthquake Catalog (ComCat)",
        doi="10.5066/F7MS3QZH",
        rights="USGS public domain",
        target="Global reported earthquakes 3.00–3.99, 1990-01-01 through 2026-12-21 UTC",
        units="UTC time, decimal degrees, reported magnitude",
        availability="Revised, queried after the fact. No original arrival times.",
        rows=sum(d["rows"] for d in entries.values()),
        files=entries,
    )
    if mode == "check" and not LEDGER.exists():
        raise FileNotFoundError(LEDGER)
    exact(LEDGER, (json.dumps(manifest, indent=1) + "\n").encode())
    print("verified", len(entries), manifest["rows"])


if __name__ == "__main__":
    main(sys.argv[1])
