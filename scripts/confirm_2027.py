"""Test the depth forecast once on earthquakes from 2027.

    python3 scripts/confirm_2027.py check    # offline: draft, freeze and verdicts
    python3 scripts/confirm_2027.py freeze   # before 2027, once the protocol is final
    python3 scripts/confirm_2027.py run      # after the date set in the protocol

`freeze` fits the sheets and weights, saves the whole forecast and records a
digest of it with the protocol, code and data. Commit those files before 2027.

`run` needs the frozen code. If the project has moved on by then, run it from
the commit that added the lock and copy the three new or changed files back.
"""

import csv
import hashlib
import io
import json
import subprocess
import sys
from datetime import datetime, timezone

try:
    from scripts import confirm
except ImportError:
    import confirm

ROOT, RESEARCH = confirm.ROOT, confirm.RESEARCH
PROTOCOL = RESEARCH / "protocol-2027.json"
LOCK = RESEARCH / "protocol-2027.lock.json"
FORECAST = RESEARCH / "forecast-2027.json"
RESERVED = ROOT / "data" / "confirm-2027.csv"
RESULT = ROOT / "public" / "data" / "confirmation-2027.json"
REHEARSAL = ROOT / "public" / "data" / "forecast.json"
COLUMNS = ["id", "time", "latitude", "longitude", "depth", "mag"]


def read(path):
    return json.loads(path.read_text("utf-8"))


def moment(text):
    return datetime.fromisoformat(text.replace("Z", "+00:00"))


def frozen_files():
    shared = [p for p in confirm.frozen_files() if p != confirm.PROTOCOL]
    own = [PROTOCOL, FORECAST, confirm.RESERVED, ROOT / "scripts" / "confirm.py", ROOT / "scripts" / "confirm_2027.py"]
    return sorted(shared + own)


def digests():
    return {p.relative_to(ROOT).as_posix(): hashlib.sha256(p.read_bytes()).hexdigest() for p in frozen_files() if p.exists()}


def moved(lock):
    now = digests()
    return sorted(k for k in set(now) | set(lock["files"]) if now.get(k) != lock["files"].get(k))


def judge(protocol, result):
    """Pass, fail or inconclusive. Too few events can never pass or fail."""
    out = []
    for h in protocol["hypotheses"]:
        values = [confirm.pick(result, path) for path in h["requires"]]
        enough = all(v["n"] >= h["minimum_events"] for v in values)
        verdict = "inconclusive" if not enough else "pass" if all(v["interval"][0] > 0 for v in values) else "fail"
        out.append({"id": h["id"], "claim": h["claim"], "primary": h["primary"], "expected": h["expected"], "verdict": verdict, "estimates": values})
    return out


def blockers(protocol, now):
    """Reasons a freeze would be invalid."""
    out = []
    if protocol["status"] != "final":
        out.append('The protocol is still a draft. Set "status" to "final" once it has been reviewed.')
    if now >= moment(protocol["window"]["start"]):
        out.append("The window has opened. A freeze now would prove nothing.")
    if LOCK.exists():
        out.append("The protocol is already frozen.")
    if RESERVED.exists() or RESULT.exists():
        out.append("Reserved data are already here.")
    return out


def atlas(*args):
    subprocess.run(["cargo", "run", "--release", "--locked", "-p", "atlas", "--", "forecast", *args], cwd=RESEARCH, check=True)


def freeze():
    protocol = read(PROTOCOL)
    if found := blockers(protocol, datetime.now(timezone.utc)):
        sys.exit("\n".join(found))
    atlas("prepare", FORECAST.relative_to(ROOT).as_posix())
    now = datetime.now(timezone.utc)
    if now >= moment(protocol["window"]["start"]):
        sys.exit("The window opened while the sheets were being fitted.")
    compiler = subprocess.run(["rustc", "--version"], cwd=RESEARCH, check=True, capture_output=True, text=True).stdout.strip()
    lock = {"frozen_at": now.isoformat(timespec="seconds"), "compiler": compiler, "files": digests()}
    LOCK.write_text(json.dumps(lock, indent=1) + "\n", encoding="utf-8")
    print("frozen", lock["frozen_at"], len(lock["files"]), "files. Commit them before the window opens.")


def reserve(raw, protocol):
    """Keep complete rows inside the download window, in time order."""
    rows, dropped = [], 0
    for r in csv.DictReader(io.StringIO(raw.decode("utf-8"))):
        good = r["depth"] and r["mag"] and 0 <= float(r["depth"]) <= 700
        if good and moment(protocol["window"]["history_from"]) <= moment(r["time"]) < moment(protocol["window"]["end"]):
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
    if datetime.now(timezone.utc) < moment(protocol["run_from"]):
        sys.exit(f"Wait until {protocol['run_from'][:10]}, so that analysts can review late events. There are no interim looks.")
    if changed := moved(lock):
        sys.exit("\n  ".join(["Changed since the freeze:", *changed])
                 + "\nRun from the frozen commit instead:\n  git worktree add ../atlas-2027 $(git log --diff-filter=A --format=%h -- research/protocol-2027.lock.json)"
                 "\n  cd ../atlas-2027 && sh scripts/setup-makoto.sh")
    if not RESERVED.exists():
        try:
            from scripts.sources import download
        except ImportError:
            from sources import download

        raw = download(protocol["source"]["url"])
        fetched = datetime.now(timezone.utc).isoformat(timespec="seconds")
        rows, dropped = reserve(raw, protocol)
        with RESERVED.open("w", encoding="utf-8", newline="") as stream:
            out = csv.writer(stream, lineterminator="\n")
            out.writerow(COLUMNS)
            out.writerows(rows)
        lock |= {"retrieved_at": fetched, "events": len(rows), "dropped": dropped,
                 "reserved_sha256": hashlib.sha256(RESERVED.read_bytes()).hexdigest()}
        LOCK.write_text(json.dumps(lock, indent=1) + "\n", encoding="utf-8")
        print(f"{len(rows)} events, {dropped} dropped")
    if hashlib.sha256(RESERVED.read_bytes()).hexdigest() != lock.get("reserved_sha256"):
        sys.exit("The reserved events differ from the ones first downloaded.")
    atlas("run", *(p.relative_to(ROOT).as_posix() for p in (FORECAST, RESERVED)), protocol["window"]["end"])
    result = read(RESULT)
    result["protocol"] = {"frozen_at": lock["frozen_at"], "retrieved_at": lock["retrieved_at"], "verdicts": judge(protocol, result)}
    RESULT.write_text(json.dumps(result, separators=(",", ":")) + "\n", encoding="utf-8")
    for v in result["protocol"]["verdicts"]:
        print(v["verdict"].ljust(12), v["id"], v["claim"])


def check():
    """A draft must be runnable. A frozen protocol and forecast never change."""
    protocol = read(PROTOCOL)
    judge(protocol, {"groups": read(REHEARSAL)["rehearsal"]})
    if not LOCK.exists():
        assert not RESERVED.exists() and not RESULT.exists(), "reserved data arrived without a freeze"
        print("2027 protocol:", protocol["status"], "and not frozen")
        return
    lock = read(LOCK)
    assert moment(lock["frozen_at"]) < moment(protocol["window"]["start"])
    changed = moved(lock)
    for path in (PROTOCOL, FORECAST):
        if path.relative_to(ROOT).as_posix() in changed:
            sys.exit(f"{path.name} differs from the one frozen before 2027.")
    if RESULT.exists():
        assert hashlib.sha256(RESERVED.read_bytes()).hexdigest() == lock["reserved_sha256"]
        result = read(RESULT)
        assert judge(protocol, result) == result["protocol"]["verdicts"]
    print("2027 protocol frozen", lock["frozen_at"], "retrieved", lock.get("retrieved_at", "not yet"))
    if changed:
        print("changed since the freeze, so run from the frozen commit:", *changed, sep="\n  ")


if __name__ == "__main__":
    {"freeze": freeze, "run": run, "check": check}[sys.argv[1] if len(sys.argv) > 1 else "check"]()
