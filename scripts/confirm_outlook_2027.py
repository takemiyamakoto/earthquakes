"""Test the live forecast once on earthquakes from 2027.

    python3 scripts/confirm_outlook_2027.py check    # offline: draft, freeze and verdicts
    python3 scripts/confirm_outlook_2027.py freeze   # before 2027, once the protocol is final
    python3 scripts/confirm_outlook_2027.py run      # after the date set in the protocol

`freeze` records a digest of the protocol, forecast, data and code. Commit the
lock before 2027.

`run` needs the frozen files. If the project has moved on by then, run it from
the commit that added the lock and copy the three new or changed files back.
It drops depth in memory before it saves or prints anything, because the depth
test in confirm_2027.py may not have run yet.
"""

import csv
import hashlib
import io
import json
import subprocess
import sys
from datetime import datetime, timezone

try:
    from scripts import confirm, confirm_2027
    from scripts.sources import download
except ImportError:
    import confirm
    import confirm_2027
    from sources import download

ROOT, RESEARCH = confirm.ROOT, confirm.RESEARCH
PROTOCOL = RESEARCH / "protocol-outlook-2027.json"
LOCK = RESEARCH / "protocol-outlook-2027.lock.json"
RESERVED = ROOT / "data" / "confirm-outlook-2027.csv"
RESULT = ROOT / "public" / "data" / "confirmation-outlook-2027.json"
PAST = ROOT / "public" / "data" / "outlook-years.json"
SCORER = ROOT / "scripts" / "score_outlook.mjs"
COLUMNS = ["id", "time", "latitude", "longitude", "mag"]
# The protocol and the forecast under test: weights, maps, flat surface and bunch sizes.
TESTED = [PROTOCOL, RESEARCH / "outlook-flat-2027.json",
          *(ROOT / "public" / "data" / name for name in ("outlook-model.json", "outlook-maps.bin", "outlook-replay.json"))]
CODE = [SCORER, *(ROOT / "src" / name for name in ("outlook.ts", "feed.ts", "catalog.ts")),
        *(ROOT / "scripts" / name for name in ("confirm.py", "confirm_2027.py", "confirm_outlook_2027.py", "sources.py"))]
HISTORY = [ROOT / "data" / "catalog.csv", confirm.RESERVED]

read, moment, judge = confirm_2027.read, confirm_2027.moment, confirm_2027.judge


def name(path):
    return path.relative_to(ROOT).as_posix()


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def digests():
    return {name(p): digest(p) for p in sorted(TESTED + CODE + HISTORY) if p.exists()}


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
    out += [f"{name(p)} is missing." for p in TESTED + CODE + HISTORY if not p.exists()]
    return out


def early(protocol, now):
    """A run before the agreed date would be an interim look."""
    if now < moment(protocol["run_from"]):
        return f"Wait until {protocol['run_from'][:10]}, so that analysts can review late events. There are no interim looks."


def freeze():
    protocol, now = read(PROTOCOL), datetime.now(timezone.utc)
    if found := blockers(protocol, now):
        sys.exit("\n".join(found))
    node = subprocess.run(["node", "--version"], check=True, capture_output=True, text=True).stdout.strip()
    lock = {"frozen_at": now.isoformat(timespec="seconds"), "node": node, "files": digests()}
    LOCK.write_text(json.dumps(lock, indent=1) + "\n", encoding="utf-8")
    print("frozen", lock["frozen_at"], len(lock["files"]), "files. Commit them before the window opens.")


def reserve(raw, protocol):
    """Complete rows inside the download window, in time order and without depth.

    Depth never leaves this function, not even as a filter or in an error."""
    window, rows, dropped = protocol["window"], [], 0
    for r in csv.DictReader(io.StringIO(raw.decode("utf-8"))):
        try:
            time = moment(r["time"])
            good = r["type"] == "earthquake" and float(r["mag"]) >= protocol["minimum_magnitude"] and abs(float(r["latitude"])) <= 90 and abs(float(r["longitude"])) <= 180
        except (KeyError, TypeError, ValueError):
            good = False
        if good and moment(window["history_from"]) <= time < moment(window["end"]):
            rows.append([r[k] for k in COLUMNS])
        else:
            dropped += 1
    return sorted(rows, key=lambda r: (r[1], r[0])), dropped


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
                 + "\nRun from the frozen commit instead:\n  git worktree add ../atlas-outlook-2027 $(git log --diff-filter=A --format=%h -- research/protocol-outlook-2027.lock.json)")
    if not RESERVED.exists():
        fetched = datetime.now(timezone.utc).isoformat(timespec="seconds")
        rows, dropped = reserve(download(protocol["source"]["url"]), protocol)
        with RESERVED.open("w", encoding="utf-8", newline="") as stream:
            out = csv.writer(stream, lineterminator="\n")
            out.writerow(COLUMNS)
            out.writerows(rows)
        lock |= {"retrieved_at": fetched, "events": len(rows), "dropped": dropped, "reserved_sha256": digest(RESERVED)}
        LOCK.write_text(json.dumps(lock, indent=1) + "\n", encoding="utf-8")
        print(f"{len(rows)} events, {dropped} dropped")
    if digest(RESERVED) != lock.get("reserved_sha256"):
        sys.exit("The reserved events differ from the ones first downloaded.")
    # The scorer writes beside the result, so a crash never looks like a finished run.
    draft = RESULT.with_suffix(".partial")
    subprocess.run(["node", name(SCORER), "run", name(RESERVED), name(draft)], cwd=ROOT, check=True)
    result = read(draft)
    result["protocol"] = {"frozen_at": lock["frozen_at"], "retrieved_at": lock["retrieved_at"], "verdicts": judge(protocol, result)}
    RESULT.write_text(json.dumps(result, separators=(",", ":")) + "\n", encoding="utf-8")
    draft.unlink()
    for v in result["protocol"]["verdicts"]:
        print(v["verdict"].ljust(12), v["id"], v["claim"])


def check():
    """A draft must be runnable. A frozen protocol and forecast never change."""
    protocol = read(PROTOCOL)
    judge(protocol, read(PAST)["years"][-1])
    if not LOCK.exists():
        assert not RESERVED.exists() and not RESULT.exists(), "reserved data arrived without a freeze"
        print("2027 forecast protocol:", protocol["status"], "and not frozen")
        return
    lock = read(LOCK)
    assert moment(lock["frozen_at"]) < moment(protocol["window"]["start"])
    changed = moved(lock)
    # Once the result is in, the website may move on to a newer model.
    fixed = TESTED[:2] if RESULT.exists() else TESTED
    if broken := [name(p) for p in fixed if name(p) in changed]:
        sys.exit("\n  ".join(["The 2027 test froze these files, and they have changed:", *broken]))
    if RESERVED.exists():
        assert RESERVED.read_text("utf-8").split("\n", 1)[0] == ",".join(COLUMNS), "unexpected columns in the reserved events"
    if RESULT.exists():
        assert digest(RESERVED) == lock["reserved_sha256"]
        result = read(RESULT)
        assert judge(protocol, result) == result["protocol"]["verdicts"]
    print("2027 forecast protocol frozen", lock["frozen_at"], "retrieved", lock.get("retrieved_at", "not yet"))
    if changed:
        print("changed since the freeze, so run from the frozen commit:", *changed, sep="\n  ")


if __name__ == "__main__":
    {"freeze": freeze, "run": run, "check": check}[sys.argv[1] if len(sys.argv) > 1 else "check"]()
