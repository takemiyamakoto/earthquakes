"""Ask USGS for the listing history of a random sample of 2016-2025 reports, and
of some that struck within hours of a large earthquake nearby.

    python3 -B sample.py probe    # four earthquakes of each earlier year, first
    python3 -B sample.py          # the samples

One request at a time, at most one a second. When USGS asks for less, the run
pauses for minutes and then goes on more slowly. At the third time it stops with
what it has. Histories go to .cache/late/delays, without depth. A run can be
stopped and started again. Earthquakes after 21 December 2026 are refused.
"""

import csv
import fcntl
import json
import math
import random
import sys
import time
from datetime import datetime, timezone
from pathlib import Path
from urllib.error import HTTPError, URLError
from urllib.parse import urlencode
from urllib.request import urlopen

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
sys.path.insert(0, str(HERE.parent / "makoto-arrivals"))
import collect  # noqa: E402

TMP = ROOT / ".cache/late/delays"
KEPT, PROBE, WHY = TMP / "sample.jsonl", TMP / "probe.jsonl", TMP / "why.json"
TABLES = ("data/history.csv", "data/catalog.csv", ".cache/soon/small.csv")
YEARS = tuple(range(2016, 2026))
PROBED = (1990, 1995, 2000, 2005, *range(2008, 2026))
LAST = "2026-12-22"
#: Earthquakes for each year, by least magnitude of the class.
SIZES = ((4.0, 54), (4.5, 40), (4.8, 22), (5.0, 13))
#: A second sample: within hours and kilometers after one of at least this size,
#: in years whose index times are real. Numbers are for all years together.
LARGE, HOURS, KM = 5.95, 6, 300
AFTER_YEARS, AFTER = tuple(range(2021, 2026)), ((4.0, 50), (4.5, 50), (4.8, 50), (5.0, 50))
SEED = 11
#: Seconds between requests, and seconds of rest after each refusal.
SPACING, RESTS = 1.1, (300, 900)
FIELDS = tuple(k for k in collect.FIELDS if k != "depth")
#: A third sample, to see whether the largest are ever late.
LARGEST = ((6.0, 40), (7.0, 20))
#: Reports with these identifiers came with a historical catalog. A few show when.
LOADED, LOADS = "iscgem", 8


def allowed(at):
    """Refuse any time after 21 December 2026."""
    if not at < LAST:
        raise ValueError(f"{at} is after 21 December 2026")
    return at


def table(years):
    """Time, place, magnitude and identifier of the reports of some years, in time order."""
    out = []
    for name in TABLES:
        with (ROOT / name).open() as f:
            for r in csv.DictReader(f):
                if int(r["time"][:4]) in years and float(r["mag"]) >= 4 - 1e-9:
                    allowed(r["time"])
                    at = datetime.fromisoformat(r["time"].replace("Z", "+00:00"))
                    out.append((at, float(r["latitude"]), float(r["longitude"]), float(r["mag"]), r["id"]))
    return sorted(out)


def size(mag):
    return max(low for low, _ in SIZES if low <= mag + 0.05)


def draw(groups, sizes):
    """A sample of each group, in an order that is balanced wherever it stops."""
    out = []
    for name, ids in sorted(groups.items()):
        n = sizes[name[-1]]
        got = random.Random(" ".join(map(str, (SEED, *name)))).sample(sorted(ids), min(n, len(ids)))
        out += [((k + 0.5) / n, *map(str, name), one) for k, one in enumerate(got)]
    return [v[-1] for v in sorted(out)]


def wanted(years=YEARS, sizes=SIZES):
    groups = {}
    for at, *_, mag, one in table(years):
        groups.setdefault((at.year, size(mag)), []).append(one)
    return draw(groups, dict(sizes))


def apart(a, b, c, d):
    """Kilometers between two places."""
    a, b, c, d = map(math.radians, (a, b, c, d))
    h = math.sin((a - c) / 2) ** 2 + math.cos(a) * math.cos(c) * math.sin((b - d) / 2) ** 2
    return 2 * 6371 * math.asin(math.sqrt(min(1, h)))


def after(years=AFTER_YEARS, sizes=AFTER):
    """Reports soon after a large earthquake close by."""
    groups, large = {}, []
    for at, lat, lon, mag, one in table(years):
        large = [q for q in large if (at - q[0]).total_seconds() < HOURS * 3600]
        if any(apart(lat, lon, *q[1:]) <= KM for q in large):
            groups.setdefault(("after", size(mag)), []).append(one)
        if mag >= LARGE:
            large.append((at, lat, lon))
    return draw(groups, dict(sizes))


class Asker:
    """One request at a time, at a pace that only ever gets slower."""

    def __init__(self):
        self.spacing, self.last, self.refused = SPACING, 0.0, 0

    def ask(self, **query):
        for left in (3, 2, 1, 0):
            time.sleep(max(0, self.last + self.spacing - time.time()))
            self.last = time.time()
            try:
                with urlopen(collect.URL + urlencode(dict(format="geojson", **query)), timeout=60) as r:
                    return json.load(r)
            except HTTPError as e:
                if e.code in (204, 404, 409):
                    return dict(missing=e.code)
                if e.code not in (429, 500, 502, 503, 504):
                    raise
                if self.refused == len(RESTS):
                    raise SystemExit(f"HTTP {e.code} again. Stopped with what is kept.") from e
                rest = RESTS[self.refused]
                self.refused, self.spacing = self.refused + 1, self.spacing * 2
                print("HTTP", e.code, "resting", rest, "s, then one request every", self.spacing, "s", flush=True)
                time.sleep(rest)
            except (URLError, TimeoutError, ConnectionError, json.JSONDecodeError) as e:
                if not left:
                    raise
                print(type(e).__name__, "resting 30 s", flush=True)
                time.sleep(30)
        raise SystemExit("No answer. Stopped with what is kept.")


def history(key, ask):
    """Every origin of one report, without depth."""
    got = ask(eventid=key, includesuperseded="true")
    if "missing" in got:
        return dict(id=key, missing=got["missing"])
    p = got["properties"]
    allowed(datetime.fromtimestamp(p["time"] / 1000, timezone.utc).isoformat())
    origins = [
        dict(
            source=q["source"], code=q["code"], status=q["status"], weight=q["preferredWeight"],
            index=q["indexTime"], update=q["updateTime"], **{k: q["properties"].get(k) for k in FIELDS},
        )
        for q in p["products"].get("origin", [])
    ]
    return dict(id=key, time=p["time"], mag=p["mag"], status=p["status"], origins=origins)


def largest(years=YEARS, sizes=LARGEST):
    groups = {}
    for *_, mag, one in table(years):
        if mag >= 5.95:
            groups.setdefault(("largest", 7.0 if mag >= 6.95 else 6.0), []).append(one)
    return draw(groups, dict(sizes))


def loaded(years=range(1990, 2026)):
    return draw({("loaded",): [one for *_, one in table(years) if one.startswith(LOADED)]}, dict(loaded=LOADS))


def gather(todo, path):
    TMP.mkdir(parents=True, exist_ok=True)
    lock = (TMP / "lock").open("w")
    fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)  # never two at once
    ask = Asker().ask
    done = {json.loads(line)["id"] for line in path.read_text().splitlines()} if path.exists() else set()
    todo = [k for k in todo if k not in done]
    print(len(done), "kept,", len(todo), "to ask", flush=True)
    began = time.time()
    for n, key in enumerate(todo, 1):
        r = history(key, ask)
        with path.open("a") as f:
            f.write(json.dumps(r) + "\n")
        if n % 100 == 0:
            print(n, "of", len(todo), round(time.time() - began), "s", flush=True)
    print("finished", round(time.time() - began), "s", flush=True)


if __name__ == "__main__":
    if sys.argv[1:] == ["probe"]:
        gather(wanted(PROBED, [(low, 1) for low, _ in SIZES]), PROBE)
    else:
        # An earthquake in two samples counts for the first.
        why = {k: name for name, ids in (("loaded", loaded()), ("largest", largest()), ("after", after()), ("random", wanted())) for k in ids}
        TMP.mkdir(parents=True, exist_ok=True)
        WHY.write_text(json.dumps(why) + "\n")
        gather(sorted(why, key=lambda k: ("random", "after", "loaded", "largest").index(why[k])), KEPT)
