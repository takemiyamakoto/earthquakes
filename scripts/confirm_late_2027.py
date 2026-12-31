"""Test once, on earthquakes from 2027, whether it helps to allow for late reports.

    python3 scripts/confirm_late_2027.py check           # offline: draft, freeze and verdicts
    python3 scripts/confirm_late_2027.py rehearse        # offline: the whole run, on 2026
    python3 scripts/confirm_late_2027.py rehearse reuse  # the same, scoring the forecasts it left before
    python3 scripts/confirm_late_2027.py freeze          # before 2027, once the protocol is final
    python3 scripts/confirm_late_2027.py run             # after the date set in the protocol

`freeze` records a digest of the protocol, the forecasts, data and code. Commit
the lock and every file it names before 2027.

`run` asks USGS for the earthquakes and then, one report at a time, for when each
was first listed. That takes about seven hours. If it stops, start it again: it
keeps what it has in .cache/late/2027. It needs the frozen files. If the project
has moved on by then, run it from the commit that added the lock and copy the
three new or changed files back. It drops depth in memory before it saves or
prints anything, because the depth test in confirm_2027.py may not have run yet.
"""

import csv
import fcntl
import hashlib
import json
import math
import re
import subprocess
import sys
import tempfile
import time
from datetime import datetime, timedelta, timezone
from http.client import HTTPException
from pathlib import Path
from urllib.error import HTTPError, URLError
from urllib.parse import quote
from urllib.request import Request, urlopen

try:
    from scripts import confirm, confirm_2027, confirm_outlook_2027, confirm_soon_2027
    from scripts.sources import AGENT
except ImportError:
    import confirm
    import confirm_2027
    import confirm_outlook_2027
    import confirm_soon_2027
    from sources import AGENT

ROOT, RESEARCH = confirm.ROOT, confirm.RESEARCH
LATE, SOON, NEXT = RESEARCH / "late", RESEARCH / "soon", RESEARCH / "next"
PROTOCOL = RESEARCH / "protocol-late-2027.json"
LOCK = RESEARCH / "protocol-late-2027.lock.json"
RESERVED = ROOT / "data" / "confirm-late-2027.csv"
RESULT = LATE / "results" / "confirmation-2027.json"
REHEARSAL = LATE / "results" / "rehearsal-2026.json"
# The shares of reports listed by each age, and what the forecasts of 2026
# expected. The fits, forests, maps and small earthquakes are those of the two
# earlier 2027 tests, and the live forecast is the website's.
SHARES, LEDGER = (LATE / "2027" / name for name in ("shares.json", "ledger.json"))
TESTED = [PROTOCOL, SHARES, LEDGER, *confirm_soon_2027.FORECAST, *confirm_soon_2027.EARLIER, *confirm_soon_2027.LIVE]
HISTORY, SCORER = confirm_soon_2027.HISTORY, ROOT / "scripts" / "score_late.mjs"
#: Where a run keeps the answers of USGS, without depth, and a rehearsal its forecasts.
CACHE = ROOT / ".cache" / "late" / "2027"

read, moment, judge = confirm_2027.read, confirm_2027.moment, confirm_2027.judge
name, digest, early, version = confirm_outlook_2027.name, confirm_outlook_2027.digest, confirm_outlook_2027.early, confirm_soon_2027.version
COLUMNS = [*confirm_outlook_2027.COLUMNS, "listed"]


# What the result depends on.


def modules(paths):
    """Rust files with everything they read by path, however deep."""
    found, todo = set(), list(paths)
    while todo:
        p = todo.pop()
        if p in found:
            continue
        found.add(p)
        todo += [(p.parent / m).resolve() for m in re.findall(r'#\[path = "([^"]+)"\]', p.read_text("utf-8"))]
    return found


def imports(path):
    """A script or module of the website with everything it imports from this project."""
    found, todo = set(), [path]
    while todo:
        p = todo.pop()
        if p in found:
            continue
        found.add(p)
        todo += [(p.parent / m).resolve() for m in re.findall(r"""from ['"](\.[^'"]+)['"]""", p.read_text("utf-8"))]
    return found


def code():
    """Everything that turns the frozen forecasts and new events into a result."""
    own = [*(LATE / "src").rglob("*.rs"), LATE / "Cargo.toml", LATE / "Cargo.lock"]
    patches = [*(RESEARCH / "patches" / "src").glob("*.rs"), RESEARCH / "patches" / "Cargo.toml", RESEARCH / "Cargo.toml", RESEARCH / "atlas" / "Cargo.toml"]
    scripts = [ROOT / "scripts" / f for f in ("confirm.py", "confirm_2027.py", "confirm_outlook_2027.py", "confirm_soon_2027.py", "confirm_late_2027.py", "sources.py",
                                              "setup-makoto.sh")]
    return [*modules(p for p in own if p.suffix == ".rs"), *own[-2:], *patches, *imports(SCORER), *scripts]


def files():
    return sorted({*TESTED, *code(), *HISTORY})


def digests():
    return {name(p): digest(p) for p in files() if p.exists()}


def moved(lock):
    now = digests()
    return sorted(k for k in set(now) | set(lock["files"]) if now.get(k) != lock["files"].get(k))


# Freezing.


def ignored(paths):
    """Files that git leaves out, so that a fresh clone would lack them."""
    names = [name(p) for p in paths]
    out = subprocess.run(["git", "check-ignore", "--stdin", "-z"], cwd=ROOT, input="\0".join(names), capture_output=True, text=True)
    if out.returncode > 1:
        raise RuntimeError("git could not say which files it ignores")
    left = {n for n in out.stdout.split("\0") if n}
    return [n for n in names if n in left or n.split("/")[0] == ".cache"]


def same(value):
    """A digest of what a file says, however it is written."""
    return hashlib.sha256(json.dumps(value, sort_keys=True).encode()).hexdigest()


def numbers():
    """A digest of all code that turns files into scores. The Python scripts only call it."""
    return same({name(p): digest(p) for p in code() if p.suffix != ".py" and p.exists()})


def blockers(protocol, now):
    """Reasons a freeze would be invalid."""
    out = []
    if protocol["status"] != "final":
        out.append('The protocol is still a draft. Set "status" to "final" once the project owner has approved it.')
    if "TO COME" in json.dumps(protocol):
        out.append("The protocol still says TO COME somewhere.")
    if now >= moment(protocol["window"]["start"]):
        out.append("The window has opened. A freeze now would prove nothing.")
    if LOCK.exists():
        out.append("The protocol is already frozen.")
    if RESERVED.exists() or RESULT.exists():
        out.append("Reserved data are already here.")
    needed = files()
    out += [f"{name(p)} is missing." for p in needed if not p.exists()]
    out += [f"{n} would be missing from a fresh clone, because git ignores it." for n in ignored(needed)]
    if not REHEARSAL.exists():
        return [*out, "Nobody has rehearsed the run."]
    past = read(REHEARSAL)
    if LEDGER.exists() and past["ledger_sha256"] != same(read(LEDGER)):
        out.append(f"{name(LEDGER)} is not the ledger that the rehearsal made.")
    if past["code_sha256"] != numbers():
        out.append("The code has changed since the rehearsal. Rehearse again.")
    return out


def frozen(now):
    """What the lock says at the start: when, with which tools, and a digest of every file."""
    return {"frozen_at": now.isoformat(timespec="seconds"), "node": version("node", "--version"), "compiler": version("rustc", "--version"), "files": digests()}


def uncommitted(names):
    """Those of some files that git does not hold as they are now."""
    out = subprocess.run(["git", "status", "--porcelain", "--untracked-files=all", "--", *names], cwd=ROOT, check=True, capture_output=True, text=True)
    return out.stdout.splitlines()


def freeze():
    protocol, now = read(PROTOCOL), datetime.now(timezone.utc)
    if found := blockers(protocol, now):
        sys.exit("\n".join(found))
    lock = frozen(now)
    save(LOCK, json.dumps(lock, indent=1) + "\n")
    print("frozen", lock["frozen_at"], len(lock["files"]), "files. Commit them before the window opens.")
    print("Not committed yet:", *uncommitted([name(LOCK), name(REHEARSAL), *lock["files"]]), sep="\n  ")


# The download.


def save(path, text):
    """Write a whole file or none of it."""
    part = path.with_name(path.name + ".part")
    part.write_text(text, encoding="utf-8")
    part.replace(path)


def stamp(at):
    return at.astimezone(timezone.utc).isoformat(timespec="milliseconds").replace("+00:00", "Z")


#: Seconds of rest after each failure of one request, and the longest time between two requests.
RESTS, SLOWEST = (60, 300, 900, 1800), 10
#: Answers that mean there is no such report any more.
GONE = (204, 404, 409)
STOPPED = "Stopped with what is kept. Start it again later to go on."


class Trouble(Exception):
    """A report for which USGS gave no answer, only errors."""


class Asker:
    """One request at a time, at a pace that only ever gets slower."""

    def __init__(self, spacing):
        self.spacing, self.last = spacing, -math.inf

    def ask(self, url):
        """The answer, or the code that says there is none. No error carries any
        part of an answer, because that might hold a depth."""
        for rest in (*RESTS, None):
            time.sleep(max(0, self.last + self.spacing - time.monotonic()))
            self.last = time.monotonic()
            try:
                with urlopen(Request(url, headers={"User-Agent": AGENT}), timeout=60) as reply:
                    return reply.status if reply.status in GONE else json.load(reply)
            except HTTPError as error:
                code = error.code
                error.close()
                if code in GONE:
                    return code
                if code != 429 and code < 500:
                    sys.exit(f"USGS refused a request with HTTP {code}. {STOPPED}")
                why = f"HTTP {code}"
            except (URLError, HTTPException, OSError, ValueError) as error:
                why = type(error).__name__
            if rest is None:
                break
            if why == "HTTP 429" or rest > RESTS[0]:
                self.spacing = max(self.spacing, min(2 * self.spacing, SLOWEST))
            print(f"{why}. Resting {rest} s, then one request every {self.spacing:g} s", flush=True)
            time.sleep(rest)
        if why == "HTTP 429":
            sys.exit(f"USGS still asks for fewer requests. {STOPPED}")
        raise Trouble(why)


def history(key, reply):
    """When a report was first listed, in milliseconds since 1970, or why nobody can tell.

    That is the first time USGS indexed a version of its origin that has a
    magnitude and is not a deletion. Nothing else in the reply is kept."""
    if isinstance(reply, int):
        return {"id": key, "listed": None, "why": f"HTTP {reply}"}
    versions = []
    try:
        for q in reply["properties"]["products"].get("origin", []):
            versions.append([int(q["indexTime"]), str(q["status"]).upper() != "DELETE" and q["properties"].get("magnitude") not in (None, "")])
    except (KeyError, TypeError, ValueError, AttributeError):
        return {"id": key, "listed": None, "why": "unexpected reply"}
    good = [at for at, counts in versions if counts]
    if not good:
        return {"id": key, "listed": None, "why": "no version with a magnitude", "versions": len(versions)}
    return {"id": key, "listed": min(good), "versions": len(versions)}


def kept(path):
    """Finished answers. A line that an interruption cut off is taken away."""
    if not path.exists():
        return {}
    text = path.read_bytes()
    whole = text[: text.rfind(b"\n") + 1]
    if len(whole) < len(text):
        with path.open("r+b") as stream:
            stream.truncate(len(whole))
    return {h["id"]: h for h in map(json.loads, whole.splitlines())}


def changed_service(found):
    """Whether USGS seems to have stopped giving earlier versions. In 2016-2026
    at least nine in ten reports had more than one."""
    return len(found) >= 200 and sum(h.get("versions", 0) > 1 for h in found.values()) < len(found) / 2


def histories(protocol, keys):
    """The first listing of every report, one request each, kept as they come."""
    path, source = CACHE / "histories.jsonl", protocol["source"]
    found, asker = kept(path), Asker(source["seconds_between_requests"])

    def one(key):
        return history(key, asker.ask(source["history"].format(id=quote(key, safe=""))))

    def keep(h):
        found[h["id"]] = h
        stream.write(json.dumps(h) + "\n")
        stream.flush()
        if changed_service(found):
            sys.exit(f"USGS gives no earlier versions of most reports, so nobody can tell when it first listed them. {STOPPED}")

    todo = [k for k in keys if k not in found]
    print(f"{len(keys) - len(todo)} histories kept, {len(todo)} to ask for", flush=True)
    with path.open("a", encoding="utf-8") as stream:
        skipped = []
        for n, key in enumerate(todo):
            try:
                keep(one(key))
            except Trouble as trouble:
                if skipped and skipped[-1] == todo[n - 1]:
                    sys.exit(f"USGS does not answer ({trouble}). {STOPPED}")
                skipped.append(key)
            if (n + 1) % 500 == 0:
                print(n + 1, "of", len(todo), flush=True)
        # Reports that gave only errors while others were answered get a second chance.
        for key in skipped:
            try:
                h = one(key)
            except Trouble as trouble:
                h = {"id": key, "listed": None, "why": str(trouble)}
                try:
                    one(next(k for k, v in found.items() if v["listed"] is not None))
                except (Trouble, StopIteration):
                    sys.exit(f"USGS does not answer ({trouble}). {STOPPED}")
            keep(h)
    return {k: found[k] for k in keys}


def listing(protocol):
    """Every report of the download without depth, how many rows were dropped and
    when it was fetched. It is fetched once, however often a run is started."""
    path = CACHE / "reports.json"
    if not path.exists():
        source = protocol["source"]
        edges = [moment(day + "T00:00:00.000Z") for day in source["parts"]]
        fetched = datetime.now(timezone.utc).isoformat(timespec="seconds")
        rows, dropped = {}, 0
        for start, end in zip(edges, edges[1:]):
            for rest in (*RESTS, None):
                time.sleep(source["seconds_between_requests"])
                try:
                    some, lost = confirm_soon_2027.stretch(protocol, start, end)
                    break
                except (RuntimeError, HTTPException) as error:
                    if rest is None:
                        sys.exit(f"USGS does not answer ({type(error).__name__}). Start again later.")
                    print(f"No list for {start:%Y-%m}. Resting {rest} s", flush=True)
                    time.sleep(rest)
            dropped += lost
            # An event on the seam of two parts comes twice and is kept once.
            rows |= {r[0]: r for r in some}
        save(path, json.dumps({"fetched": fetched, "dropped": dropped, "rows": sorted(rows.values(), key=lambda r: (r[1], r[0]))}) + "\n")
    got = read(path)
    if moment(got["fetched"]) < moment(protocol["run_from"]):
        sys.exit(f"{name(path)} was fetched before the agreed date.")
    return got["rows"], got["dropped"], got["fetched"]


def told(row, listed):
    """A row with its listing time, never before the earthquake. Without one, the
    report counts as listed when it struck."""
    at = moment(row[1])
    first = at if listed is None else max(at, datetime.fromtimestamp(0, timezone.utc) + timedelta(milliseconds=listed))
    return [row[0], stamp(at), *row[2:], stamp(first)]


def write(path, rows):
    with path.open("w", encoding="utf-8", newline="") as stream:
        out = csv.writer(stream, lineterminator="\n")
        out.writerow(COLUMNS)
        out.writerows(sorted(rows, key=lambda r: (r[1], r[0])))


def table(path):
    with path.open(encoding="utf-8", newline="") as stream:
        return list(csv.DictReader(stream))


def reserve(protocol, lock):
    """Download the reserved events, or finish what an interrupted run began.

    The lock holds the digest before the table gets its name, so a table without
    one is never taken for finished, and no second download can replace it."""
    draft = RESERVED.with_suffix(".partial")
    if "reserved_sha256" not in lock:
        rows, dropped, fetched = listing(protocol)
        found = histories(protocol, [r[0] for r in rows])
        write(draft, [told(r, found[r[0]]["listed"]) for r in rows])
        lock |= {"retrieved_at": fetched, "listed_at": datetime.now(timezone.utc).isoformat(timespec="seconds"), "events": len(rows), "dropped": dropped,
                 "unread": sorted(k for k, h in found.items() if h["listed"] is None), "reserved_sha256": digest(draft)}
        save(LOCK, json.dumps(lock, indent=1) + "\n")
        print(f"{len(rows)} events, {dropped} dropped, {len(lock['unread'])} without a readable history")
    if not draft.exists():
        sys.exit(f"{name(RESERVED)} was downloaded on {lock['retrieved_at'][:10]} and is gone. Restore it. A second download would not be the same.")
    draft.replace(RESERVED)


#: The largest part of reports whose history may be unreadable.
UNREAD = 0.01


def unfit(rows, unread):
    """Why these listing times allow no verdict, or None."""
    big = [r for r in rows if float(r["mag"]) >= 5]
    for label, some in (("the reports", rows), ("the reports of M5 and above", big)):
        n = sum(r["id"] in unread for r in some)
        if n > UNREAD * len(some):
            return f"USGS gave no readable history for {n} of {len(some)}, more than 1% of {label}."
    prompt = sum(moment(r["listed"]) - moment(r["time"]) <= timedelta(days=1) for r in big)
    if prompt < len(big) / 2:
        return f"Only {prompt} of {len(big)} reports of M5 and above were listed within a day, so USGS must have indexed old reports again."
    return None


# How promptly reports came, against what the shares expect.


def apart(a, b, c, d):
    """Kilometers between two places."""
    a, b, c, d = map(math.radians, (a, b, c, d))
    h = math.sin((a - c) / 2) ** 2 + math.cos(a) * math.cos(c) * math.sin((b - d) / 2) ** 2
    return 2 * 6371 * math.asin(math.sqrt(min(1, h)))


def promptness(rows, shares, start, end, unread=(), age=1):
    """By size, the share of the reports of a window that were listed within a day,
    and what the table of shares expects for their regions and for those that
    struck within hours of a large earthquake nearby."""
    ages = shares["ages_days"]
    k = next(i for i, a in enumerate(ages) if a > age)
    part = math.log(age / ages[k - 1]) / math.log(ages[k] / ages[k - 1])
    lows, stages = [low for low, _ in shares["classes"]], [(shares[f"{s}_rule"], shares[s]) for s in ("after_large", "after_large_later")]
    out = [[0, 0, 0.0] for _ in lows]
    large = []
    for r in rows:
        at, lat, lon, mag = moment(r["time"]), float(r["latitude"]), float(r["longitude"]), float(r["mag"])
        turn = (lon + 180) % 360 - 180
        since = min(((at - t).total_seconds() / 86400 for t, a, b in large if t < at and apart(lat, lon, a, b) <= stages[0][0]["km"]), default=math.inf)
        if mag >= stages[0][0]["least_mag"]:
            large = [q for q in large if at - q[0] < timedelta(days=1)] + [(at, lat, lon)]
        if not start <= at < end or r["id"] in unread:
            continue
        region = next(n for n, v in shares["regions"].items() if any(s <= lat <= n_ and w <= turn <= e for s, n_, w, e in v["boxes"]))
        curve = next((t for rule, t in stages if since <= rule["to_days"]), shares["share"])
        c = max(i for i, low in enumerate(lows) if i == 0 or mag >= low)
        v = curve[region][c]
        out[c][0] += 1
        out[c][1] += moment(r["listed"]) - at <= timedelta(days=age)
        out[c][2] += v[k - 1] * (1 - part) + v[k] * part
    return [{"from_magnitude": low, "reports": n, "listed_within_a_day": round(got / n, 4) if n else None, "expected": round(due / n, 4) if n else None}
            for low, (n, got, due) in zip(lows, out)]


# Issuing and scoring.


def issue(soon, earlier, shares, ledger, replace, window, events, out):
    """Issue the four forecasts for every day of a window. Nothing is fitted."""
    subprocess.run(["cargo", "build", "--release", "--locked", "--manifest-path", name(LATE / "Cargo.toml"), "--bin", "issue"], cwd=ROOT, check=True)
    tool = LATE / "target" / "release" / "issue"
    out.mkdir(parents=True, exist_ok=True)
    subprocess.run([*map(str, (tool, soon, earlier, shares, ledger)), replace, *window, str(events), str(out)], cwd=ROOT, check=True)


def before(replace, events, out):
    """Earthquakes of the older tables up to the moment from which new ones replace
    them. One whose time was revised across that moment is not counted twice."""
    again = {r["id"] for r in table(events)}
    rows = [[r[k] for k in COLUMNS[:-1]] for path in HISTORY[1:] for r in table(path) if moment(r["time"]) < replace and r["id"] not in again]
    with out.open("w", encoding="utf-8", newline="") as stream:
        csv.writer(stream, lineterminator="\n").writerows([COLUMNS[:-1], *rows])


def score(forecasts, live, replace, end, events, out):
    """Compare the forecasts with each other and with the live one."""
    # Write beside the result, so a crash never looks like a finished run.
    draft = out.with_suffix(".partial")
    draft.parent.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory() as folder:
        older = Path(folder) / "earlier.csv"
        before(moment(replace + "T00:00:00.000Z"), events, older)
        subprocess.run(["node", name(SCORER), str(forecasts), str(live), end, str(events), str(older), str(draft)], cwd=ROOT, check=True)
    return draft


#: The rehearsal: 2026 with every forecast as it stood before that year, and the
#: tables replaced from as long before the window as in the real run.
PAST = ROOT / ".cache"
REHEARSED = {"replace": "2025-09-01", "start": "2026-01-01", "end": "2026-12-22"}
BEFORE = {"soon": PAST / "soon" / "2026", "earlier": PAST / "next" / "2026", "shares": PAST / "late" / "delays" / "shares-2026.json", "ledger": CACHE / "ledger-2025.json"}
LIVE_BEFORE, LISTED = PAST / "outlook" / "windows" / "2026", PAST / "late" / "delays" / "listed-1.csv"
SMALL = PAST / "soon" / "small.csv"


def past_events(out):
    """The events of the rehearsal in the form of a real download. Listing times
    are real for all M4.8+ of 2026, and drawn from real ones for most others."""
    window = [moment(REHEARSED[k] + "T00:00:00.000Z") for k in ("replace", "end")]
    with LISTED.open(encoding="utf-8", newline="") as stream:
        listed = {r["id"]: r["listed"] for r in csv.DictReader(stream)}
    rows = {}
    for path in (*HISTORY[1:], SMALL):
        for r in table(path):
            if float(r["mag"]) >= 4 and window[0] <= moment(r["time"]) < window[1]:
                if r["id"] in rows:
                    sys.exit(f"{r['id']} is in two tables.")
                rows[r["id"]] = [*(r[k] for k in COLUMNS[:-1]), listed[r["id"]]]
    write(out, rows.values())


def origin(events):
    """What the forecasts of a rehearsal are made from."""
    given = [p for v in BEFORE.values() for p in (sorted(v.iterdir()) if v.is_dir() else [v])]
    return {**REHEARSED, "files": {name(p): digest(p) for p in (events, *given, *HISTORY, *(p for p in code() if p.suffix in (".rs", ".toml", ".lock")))}}


def finished(folder, days):
    """Whether a folder holds forecasts of every cell for every day."""
    path = folder / "about.json"
    if not path.exists():
        return False
    about = read(path)
    sizes = [(folder / f"{arm}.bin") for arm in ("aware", "unchanged", "large", "complete")]
    return len(about["starts"]) == days and all(p.exists() and p.stat().st_size == 4 * days * about["cells"] for p in sizes)


def rehearse(reuse=False):
    """Every step but the download, on 2026. Its forecasts stay in .cache/late/2027
    and `rehearse reuse` scores them again without making them. `run` cannot."""
    CACHE.mkdir(parents=True, exist_ok=True)
    if lacking := [name(p) for p in (*BEFORE.values(), LIVE_BEFORE, LISTED, SMALL) if not p.exists()]:
        sys.exit(f"The rehearsal needs {', '.join(lacking)}. Only research/late/2027/ledger.py makes the ledger. The earlier studies left the rest.")
    events, forecasts = CACHE / "rehearsal.csv", CACHE / "rehearsal"
    past_events(events)
    window, source = (REHEARSED["start"], REHEARSED["end"]), forecasts / "from.json"
    days = (moment(window[1] + "T00:00:00Z") - moment(window[0] + "T00:00:00Z")).days
    made = "made for this rehearsal"
    if reuse:
        if not finished(forecasts, days):
            sys.exit(f"{name(forecasts)} does not hold finished forecasts.")
        if not source.exists():
            made = "made earlier. Nothing says from which files"
        elif read(source) != origin(events):
            sys.exit("Those forecasts were made from other files. Rehearse without reuse.")
    else:
        source.unlink(missing_ok=True)
        basis = origin(events)
        issue(**BEFORE, replace=REHEARSED["replace"], window=window, events=events, out=forecasts)
        if not finished(forecasts, days):
            sys.exit("The forecasts are not complete.")
        save(source, json.dumps(basis, indent=1) + "\n")
    print("forecasts", made, flush=True)
    draft = score(forecasts, LIVE_BEFORE, REHEARSED["replace"], REHEARSED["end"], events, REHEARSAL)
    ledger = read(forecasts / "about.json")["ledger"]
    result = {"about": "Exploratory. 2026 shaped every forecast here and had been scored before, so this checks the code and is not evidence.",
              "forecasts": made, "ledger_sha256": same(ledger), "code_sha256": numbers(), **read(draft)}
    result["promptness"] = promptness(table(events), read(BEFORE["shares"]), *(moment(w + "T00:00:00Z") for w in window))
    save(REHEARSAL, json.dumps(result, indent=1) + "\n")
    draft.unlink()
    show(judge(read(PROTOCOL), result))
    if not LEDGER.exists():
        save(LEDGER, json.dumps(ledger) + "\n")
        print("wrote", name(LEDGER))
    elif same(read(LEDGER)) != same(ledger):
        print(f"{name(LEDGER)} is not the ledger of these forecasts, so a freeze would be refused.")


def show(verdicts):
    for v in verdicts:
        print(v["verdict"].ljust(12), v["id"], *(f"{e['gain']:+.4f} [{e['interval'][0]:+.4f}, {e['interval'][1]:+.4f}]" for e in v["estimates"]), v["claim"])


# The one run.


def run():
    if not LOCK.exists():
        sys.exit("Freeze the protocol first.")
    lock, protocol = read(LOCK), read(PROTOCOL)
    if RESULT.exists() or "result_sha256" in lock:
        sys.exit("The confirmatory run already happened. Any further run is exploratory.")
    if wait := early(protocol, datetime.now(timezone.utc)):
        sys.exit(wait)
    if changed := moved(lock):
        sys.exit("\n  ".join(["Changed since the freeze:", *changed])
                 + "\nRun from the frozen commit instead:\n  git worktree add ../atlas-late-2027 $(git log --diff-filter=A --format=%h -- research/protocol-late-2027.lock.json)"
                 "\n  cd ../atlas-late-2027 && npm ci --ignore-scripts && sh scripts/setup-makoto.sh")
    CACHE.mkdir(parents=True, exist_ok=True)
    with (CACHE / "lock").open("w") as alone:
        try:
            fcntl.flock(alone, fcntl.LOCK_EX | fcntl.LOCK_NB)
        except OSError:
            sys.exit("Another run is under way.")
        if not RESERVED.exists():
            reserve(protocol, lock)
        if digest(RESERVED) != lock.get("reserved_sha256"):
            sys.exit("The reserved events differ from the ones first downloaded.")
        decide(protocol, lock)


def decide(protocol, lock):
    """Issue, score and judge. The forecasts are always made anew."""
    window = protocol["window"]
    replace, start, end = (window[k][:10] for k in ("history_from", "start", "end"))
    with tempfile.TemporaryDirectory() as folder:
        forecasts = Path(folder)
        issue(SOON / "2027", NEXT / "2027", SHARES, LEDGER, replace, (start, end), RESERVED, forecasts)
        draft = score(forecasts, confirm_soon_2027.LIVE[0].parent, replace, end, RESERVED, RESULT)
    result, rows = read(draft), table(RESERVED)
    result["promptness"] = promptness(rows, read(SHARES), moment(window["start"]), moment(window["end"]), set(lock["unread"]))
    result["protocol"] = {"frozen_at": lock["frozen_at"], "retrieved_at": lock["retrieved_at"], "unread": len(lock["unread"]), **verdicts(protocol, lock, rows, result)}
    save(RESULT, json.dumps(result, indent=1) + "\n")
    draft.unlink()
    save(LOCK, json.dumps(lock | {"result_sha256": digest(RESULT)}, indent=1) + "\n")
    if "no_verdict" in result["protocol"]:
        print("No verdict.", result["protocol"]["no_verdict"])
    else:
        show(result["protocol"]["verdicts"])


def verdicts(protocol, lock, rows, result):
    """The verdicts, or why there are none."""
    if why := unfit(rows, set(lock["unread"])):
        return {"no_verdict": why}
    return {"verdicts": judge(protocol, result)}


def check():
    """A draft must be runnable. A frozen protocol and forecast never change."""
    protocol = read(PROTOCOL)
    if REHEARSAL.exists():
        judge(protocol, read(REHEARSAL))
    if not LOCK.exists():
        assert not RESERVED.exists() and not RESULT.exists(), "reserved data arrived without a freeze"
        print("2027 late report protocol:", protocol["status"], "and not frozen", *([] if REHEARSAL.exists() else ["or rehearsed"]))
        return
    lock = read(LOCK)
    assert moment(lock["frozen_at"]) < moment(protocol["window"]["start"])
    changed = moved(lock)
    # Once the result is in, the website and the earlier designs may move on.
    fixed = [PROTOCOL, SHARES, LEDGER] if RESULT.exists() else TESTED
    if broken := [name(p) for p in fixed if name(p) in changed]:
        sys.exit("\n  ".join(["The 2027 test froze these files, and they have changed:", *broken]))
    if RESERVED.exists():
        assert RESERVED.read_text("utf-8").split("\n", 1)[0] == ",".join(COLUMNS), "unexpected columns in the reserved events"
    if RESULT.exists():
        assert digest(RESERVED) == lock["reserved_sha256"]
        result = read(RESULT)
        assert lock.get("result_sha256", digest(RESULT)) == digest(RESULT), "the result has changed since the run"
        again = verdicts(protocol, lock, table(RESERVED), result)
        assert all(result["protocol"].get(k) == v for k, v in again.items())
    print("2027 late report protocol frozen", lock["frozen_at"], "retrieved", lock.get("retrieved_at", "not yet"))
    if changed:
        print("changed since the freeze, so run from the frozen commit:", *changed, sep="\n  ")


if __name__ == "__main__":
    task, *more = sys.argv[1:] or ["check"]
    if task == "rehearse" and more in ([], ["reuse"]):
        rehearse(bool(more))
    elif task in ("freeze", "run", "check") and not more:
        {"freeze": freeze, "run": run, "check": check}[task]()
    else:
        sys.exit("usage: confirm_late_2027.py check | rehearse [reuse] | freeze | run")
