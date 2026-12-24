"""Test the first-week forecast design once on earthquakes from 2027.

    python3 scripts/confirm_soon_2027.py check      # offline: draft, freeze and verdicts
    python3 scripts/confirm_soon_2027.py rehearse   # offline: the whole run, on 2026
    python3 scripts/confirm_soon_2027.py freeze     # before 2027, once the protocol is final
    python3 scripts/confirm_soon_2027.py run        # after the date set in the protocol

`freeze` records a digest of the protocol, the three forecasts, data and code.
Commit the lock before 2027.

`run` needs the frozen files. If the project has moved on by then, run it from
the commit that added the lock and copy the three new or changed files back.
It drops depth in memory before it saves or prints anything, because the depth
test in confirm_2027.py may not have run yet.
"""

import csv
import json
import subprocess
import sys
import tempfile
from datetime import datetime, timedelta, timezone
from pathlib import Path

try:
    from scripts import confirm, confirm_2027, confirm_outlook_2027
    from scripts.sources import download
except ImportError:
    import confirm
    import confirm_2027
    import confirm_outlook_2027
    from sources import download

ROOT, RESEARCH = confirm.ROOT, confirm.RESEARCH
SOON, NEXT = RESEARCH / "soon", RESEARCH / "next"
PROTOCOL = RESEARCH / "protocol-soon-2027.json"
LOCK = RESEARCH / "protocol-soon-2027.lock.json"
RESERVED = ROOT / "data" / "confirm-soon-2027.csv"
RESULT = SOON / "results" / "confirmation-2027.json"
REHEARSAL = SOON / "results" / "rehearsal-2026.json"
DAYS = (1, 7, 30)
# The new forecast with the smaller and older earthquakes it reads, the earlier
# design and the live forecast. The last two were frozen for their own tests.
FORECAST = [SOON / "2027" / name for name in ("maps.bin", "small.csv", "old.csv", *(f"{d}.json" for d in DAYS))]
EARLIER = [NEXT / "2027" / name for name in ("maps.bin", *(f"{d}.json" for d in DAYS))]
LIVE = [ROOT / "public" / "data" / name for name in ("outlook-model.json", "outlook-maps.bin")]
TESTED = [PROTOCOL, *FORECAST, *EARLIER, *LIVE]
SCORER = ROOT / "scripts" / "score_soon.mjs"
HISTORY = [ROOT / "data" / name for name in ("history.csv", "catalog.csv", "confirm-2026.csv")]
#: The earlier design reads earthquakes from this size up, as its own protocol sets.
EARLIER_MINIMUM = 4.8

read, moment, judge = confirm_2027.read, confirm_2027.moment, confirm_2027.judge
name, digest, early, reserve = (getattr(confirm_outlook_2027, k) for k in ("name", "digest", "early", "reserve"))
COLUMNS = confirm_outlook_2027.COLUMNS


def code():
    """Everything that turns the frozen forecasts and new events into a result."""
    rust = [p for folder in (SOON, NEXT, RESEARCH / "atlas", RESEARCH / "outlook", RESEARCH / "patches") for part in ("src/*.rs", "Cargo.toml")
            for p in folder.glob(part)]
    web = [ROOT / "src" / f for f in ("outlook.ts", "feed.ts", "catalog.ts")]
    scripts = [ROOT / "scripts" / f for f in ("score_soon.mjs", "score_outlook.mjs", "confirm.py", "confirm_2027.py", "confirm_outlook_2027.py",
                                              "confirm_soon_2027.py", "sources.py", "setup-makoto.sh")]
    return [*rust, SOON / "Cargo.lock", NEXT / "Cargo.lock", ROOT / "model" / "src" / "geometry.rs", *web, *scripts]


def digests():
    return {name(p): digest(p) for p in sorted({*TESTED, *code(), *HISTORY}) if p.exists()}


def moved(lock):
    now = digests()
    return sorted(k for k in set(now) | set(lock["files"]) if now.get(k) != lock["files"].get(k))


def blockers(protocol, now):
    """Reasons a freeze would be invalid."""
    out = []
    if protocol["status"] != "final":
        out.append('The protocol is still a draft. Set "status" to "final" once the project owner has approved it.')
    if now >= moment(protocol["window"]["start"]):
        out.append("The window has opened. A freeze now would prove nothing.")
    if LOCK.exists():
        out.append("The protocol is already frozen.")
    if RESERVED.exists() or RESULT.exists():
        out.append("Reserved data are already here.")
    out += [f"{name(p)} is missing." for p in TESTED + code() + HISTORY if not p.exists()]
    return out


def version(*command):
    return subprocess.run(command, cwd=SOON, check=True, capture_output=True, text=True).stdout.strip()


def freeze():
    protocol, now = read(PROTOCOL), datetime.now(timezone.utc)
    if found := blockers(protocol, now):
        sys.exit("\n".join(found))
    lock = {"frozen_at": now.isoformat(timespec="seconds"), "node": version("node", "--version"), "compiler": version("rustc", "--version"), "files": digests()}
    LOCK.write_text(json.dumps(lock, indent=1) + "\n", encoding="utf-8")
    print("frozen", lock["frozen_at"], len(lock["files"]), "files. Commit them before the window opens.")


def stamp(time):
    """A moment as the service reads it. Whole days stay as the protocol lists them."""
    return time.strftime("%Y-%m-%d" if time == time.replace(hour=0, minute=0, second=0, microsecond=0) else "%Y-%m-%dT%H:%M:%S")


def stretch(protocol, start, end):
    """Rows of one stretch of time, without depth, and how many were dropped.

    The service refuses a request for more than `limit` rows. No month since 1990
    came within a fifth of it, but a stretch that does is fetched as two halves."""
    source = protocol["source"]
    try:
        raw = download(source["url"].format(start=stamp(start), end=stamp(end)))
        full = raw.count(b"\n") > source["limit"]
    except RuntimeError as error:
        if "HTTP Error 400" not in str(error):
            raise
        full = True
    if not full:
        return reserve(raw, protocol)
    if end - start < timedelta(hours=2):
        sys.exit(f"More than {source['limit']} rows within two hours of {stamp(start)}.")
    middle = start + timedelta(seconds=(end - start).total_seconds() // 120 * 60)
    (a, lost), (b, more) = stretch(protocol, start, middle), stretch(protocol, middle, end)
    return a + b, lost + more


def gather(protocol):
    """Every part of the download as one table in time order. An event on the
    seam of two parts comes twice and is kept once."""
    edges = [moment(day + "T00:00:00.000Z") for day in protocol["source"]["parts"]]
    rows, dropped = {}, 0
    for start, end in zip(edges, edges[1:]):
        found, lost = stretch(protocol, start, end)
        dropped += lost
        rows |= {r[0]: r for r in found}
    return sorted(rows.values(), key=lambda r: (r[1], r[0])), dropped


def larger(events, folder):
    """The reserved events that the earlier design reads, in a file of their own."""
    out = Path(folder) / "earlier.csv"
    with events.open(encoding="utf-8", newline="") as source, out.open("w", encoding="utf-8", newline="") as stream:
        rows = csv.reader(source)
        table = csv.writer(stream, lineterminator="\n")
        table.writerow(next(rows))
        table.writerows(r for r in rows if float(r[COLUMNS.index("mag")]) >= EARLIER_MINIMUM)
    return out


def score(forecast, earlier, live, start, end, events, out):
    """Issue the new and the earlier forecast, then compare them and the live
    one. One time window at a time needs about 800 MB of scratch space, removed
    at the end."""
    for crate in (SOON, NEXT):
        subprocess.run(["cargo", "build", "--release", "--locked", "--manifest-path", name(crate / "Cargo.toml")], cwd=ROOT, check=True)
    files = [*HISTORY[1:], *([events] if events else [])]
    horizons = []
    for days in DAYS:
        with tempfile.TemporaryDirectory() as folder:
            part = Path(folder) / "part.json"
            given = {"new": events, "earlier": larger(events, folder) if events else None}
            for key, crate, saved in (("new", SOON, forecast), ("earlier", NEXT, earlier)):
                (Path(folder) / key).mkdir()
                tool = crate / "target" / "release" / crate.name
                subprocess.run([str(tool), "issue", str(saved), str(days), start, end, str(given[key] or "-"), str(Path(folder) / key / str(days))], cwd=ROOT, check=True)
            subprocess.run(["node", name(SCORER), str(Path(folder) / "new"), str(Path(folder) / "earlier"), str(live), end, str(days), *map(str, files), str(part)],
                           cwd=ROOT, check=True)
            horizons += read(part)["horizons"]
    # Write beside the result, so a crash never looks like a finished run.
    draft = out.with_suffix(".partial")
    draft.write_text(json.dumps({"horizons": horizons}, separators=(",", ":")) + "\n", encoding="utf-8")
    return draft


def rehearse():
    """Every step on 2026, with all three forecasts as they stood before it.
    Needs the models left by `soon freeze`, `next freeze` and `outlook past`."""
    cache = ROOT / ".cache"
    draft = score(cache / "soon" / "2026", cache / "next" / "2026", cache / "outlook" / "windows" / "2026", "2026-01-01", "2026-12-22", None, REHEARSAL)
    result = read(draft)
    result = {"about": "Exploratory. 2026 shaped all three forecasts and had been scored before, so this checks the code and is not evidence.", **result}
    REHEARSAL.write_text(json.dumps(result, indent=1) + "\n", encoding="utf-8")
    draft.unlink()
    for v in judge(read(PROTOCOL), result):
        print(v["verdict"].ljust(12), v["id"], *(f"{e['gain']:+.4f} [{e['interval'][0]:+.4f}, {e['interval'][1]:+.4f}]" for e in v["estimates"]))


def run():
    if not LOCK.exists():
        sys.exit("Freeze the protocol first.")
    lock, protocol = read(LOCK), read(PROTOCOL)
    if RESULT.exists():
        sys.exit("The confirmatory run already happened. Any further run is exploratory.")
    if wait := early(protocol, datetime.now(timezone.utc)):
        sys.exit(wait)
    if changed := moved(lock):
        sys.exit("\n  ".join(["Changed since the freeze:", *changed])
                 + "\nRun from the frozen commit instead:\n  git worktree add ../atlas-soon-2027 $(git log --diff-filter=A --format=%h -- research/protocol-soon-2027.lock.json)"
                 "\n  cd ../atlas-soon-2027 && npm ci --ignore-scripts && sh scripts/setup-makoto.sh")
    if not RESERVED.exists():
        fetched = datetime.now(timezone.utc).isoformat(timespec="seconds")
        rows, dropped = gather(protocol)
        with RESERVED.open("w", encoding="utf-8", newline="") as stream:
            out = csv.writer(stream, lineterminator="\n")
            out.writerow(COLUMNS)
            out.writerows(rows)
        lock |= {"retrieved_at": fetched, "events": len(rows), "dropped": dropped, "reserved_sha256": digest(RESERVED)}
        LOCK.write_text(json.dumps(lock, indent=1) + "\n", encoding="utf-8")
        print(f"{len(rows)} events, {dropped} dropped")
    if digest(RESERVED) != lock.get("reserved_sha256"):
        sys.exit("The reserved events differ from the ones first downloaded.")
    window = protocol["window"]
    draft = score(SOON / "2027", NEXT / "2027", ROOT / "public" / "data", window["start"][:10], window["end"][:10], RESERVED, RESULT)
    result = read(draft)
    result["protocol"] = {"frozen_at": lock["frozen_at"], "retrieved_at": lock["retrieved_at"], "verdicts": judge(protocol, result)}
    RESULT.write_text(json.dumps(result, indent=1) + "\n", encoding="utf-8")
    draft.unlink()
    for v in result["protocol"]["verdicts"]:
        print(v["verdict"].ljust(12), v["id"], v["claim"])


def check():
    """A draft must be runnable. A frozen protocol and forecast never change."""
    protocol = read(PROTOCOL)
    judge(protocol, read(REHEARSAL))
    if not LOCK.exists():
        assert not RESERVED.exists() and not RESULT.exists(), "reserved data arrived without a freeze"
        print("2027 first-week design protocol:", protocol["status"], "and not frozen")
        return
    lock = read(LOCK)
    assert moment(lock["frozen_at"]) < moment(protocol["window"]["start"])
    changed = moved(lock)
    # Once the result is in, the website and the earlier design may move on.
    fixed = [PROTOCOL, *FORECAST] if RESULT.exists() else TESTED
    if broken := [name(p) for p in fixed if name(p) in changed]:
        sys.exit("\n  ".join(["The 2027 test froze these files, and they have changed:", *broken]))
    if RESERVED.exists():
        assert RESERVED.read_text("utf-8").split("\n", 1)[0] == ",".join(COLUMNS), "unexpected columns in the reserved events"
    if RESULT.exists():
        assert digest(RESERVED) == lock["reserved_sha256"]
        result = read(RESULT)
        assert judge(protocol, result) == result["protocol"]["verdicts"]
    print("2027 first-week design protocol frozen", lock["frozen_at"], "retrieved", lock.get("retrieved_at", "not yet"))
    if changed:
        print("changed since the freeze, so run from the frozen commit:", *changed, sep="\n  ")


if __name__ == "__main__":
    {"freeze": freeze, "rehearse": rehearse, "run": run, "check": check}[sys.argv[1] if len(sys.argv) > 1 else "check"]()
