"""Optional separate unscored issue. Never downloads or reads a 2027 origin."""

import csv
import io
import json
from datetime import datetime, timezone, timedelta
from pathlib import Path
import sys
from urllib.parse import urlencode
from urllib.request import Request, urlopen
from hashlib import sha256

HERE = Path(__file__).resolve().parent
BOUND = datetime(2027, 1, 1, tzinfo=timezone.utc)
FIRST = datetime(2026, 12, 22, tzinfo=timezone.utc)


def iso(t):
    return (
        t.astimezone(timezone.utc)
        .isoformat(timespec="milliseconds")
        .replace("+00:00", "Z")
    )


def parameters(clock):
    if not FIRST <= clock < BOUND - timedelta(days=1):
        raise ValueError("Outside the permitted 2026 snapshot period")
    end = clock.replace(microsecond=0)
    start = end - timedelta(days=31)
    query = urlencode(
        dict(
            format="csv",
            starttime=iso(start),
            endtime=iso(end - timedelta(milliseconds=1)),
            minmagnitude=3,
            eventtype="earthquake",
            orderby="time-asc",
        )
    )
    return "https://earthquake.usgs.gov/fdsnws/event/1/query?" + query, start, end


def capture(out):
    url, start, end = parameters(datetime.now(timezone.utc))
    if out.exists():
        raise ValueError("use a new destination")
    with urlopen(
        Request(url, headers={"User-Agent": "Seismic-Atlas/1.0"}), timeout=100
    ) as f:
        body = f.read()
    receipt = datetime.now(timezone.utc)
    issue = end.replace(hour=0, minute=0, second=0) + timedelta(days=1)
    if receipt >= issue or issue >= BOUND:
        raise ValueError("Unavailable by issue")
    events = []
    seen = set()
    rows = 0
    for r in csv.DictReader(io.StringIO(body.decode())):
        rows += 1
        if not iso(start) <= r["time"] < iso(end):
            raise ValueError("Timestamp")
        mag = float(r["mag"])
        if r["type"] != "earthquake" or mag < 3:
            continue
        if r["id"] in seen:
            raise ValueError("Duplicate event")
        seen.add(r["id"])
        events.append(
            [r["time"], float(r["latitude"]), float(r["longitude"]), mag, r["id"]]
        )
    if not 0 < rows < 20000 or not events:
        raise ValueError("Incomplete feed")
    data = dict(
        source="USGS ANSS ComCat, 10.5066/F7MS3QZH, public domain",
        url=url,
        received=iso(receipt),
        since=iso(start),
        cut=iso(end),
        issue=iso(issue),
        rows=rows,
        sha256=sha256(body).hexdigest(),
        fields=["timeUTC", "lat", "lon", "magnitude", "id"],
        events=events,
    )
    with out.open("x") as f:
        json.dump(data, f, separators=(",", ":"))
    print(
        "issue", iso(issue), "received", iso(receipt), "rows", rows, "kept", len(events)
    )


if __name__ == "__main__":
    capture(Path(sys.argv[1]))
