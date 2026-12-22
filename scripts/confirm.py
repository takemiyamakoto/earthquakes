"""Test the frozen protocol once on earthquakes nobody here has examined.

    python3 scripts/confirm.py freeze   # before any reserved data exist locally
    python3 scripts/confirm.py run      # download, score, judge, record
    python3 scripts/confirm.py check    # offline: protocol, data and verdicts

`freeze` stores a digest of the protocol, each model source file and the
training data. `run` refuses to start if any of them changed, and refuses to
run twice.
"""

import csv
import hashlib
import io
import json
import subprocess
import sys
from datetime import datetime, timezone
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
RESEARCH = ROOT / "research"
PROTOCOL = RESEARCH / "protocol.json"
LOCK = RESEARCH / "protocol.lock.json"
RESERVED = ROOT / "data" / "confirm-2026.csv"
RESULT = ROOT / "public" / "data" / "confirmation.json"


def frozen_files():
    code = [p for folder in ("patches", "atlas") for p in (RESEARCH / folder).rglob("*") if p.suffix in (".rs", ".toml")]
    code += [ROOT / "model" / "src" / name for name in ("geometry.rs", "surface.rs", "plane.rs")]
    fixed = [PROTOCOL, RESEARCH / "Cargo.toml", RESEARCH / "Cargo.lock", ROOT / "scripts" / "setup-makoto.sh",
             ROOT / "data" / "catalog.csv", ROOT / "data" / "history.csv", ROOT / "public" / "plates" / "PB2002_boundaries.json"]
    return sorted(set(code + fixed))


def digests():
    return {p.relative_to(ROOT).as_posix(): hashlib.sha256(p.read_bytes()).hexdigest() for p in frozen_files()}


def pick(result, path):
    for key in path:
        if isinstance(key, dict):
            result = next(r for r in result if all(r[k] == v for k, v in key.items()))
        else:
            result = result[key]
    return result


def judge(protocol, result):
    """A claim passes only if every listed interval lies above zero."""
    out = []
    for h in protocol["hypotheses"]:
        values = [pick(result, path) for path in h["requires"]]
        out.append({"id": h["id"], "claim": h["claim"], "expected": h["expected"], "passed": all(v["interval"][0] > 0 for v in values), "estimates": values})
    return out


def freeze():
    if RESERVED.exists() or RESULT.exists():
        sys.exit("Reserved data are already here. A freeze now would prove nothing.")
    lock = {"frozen_at": datetime.now(timezone.utc).isoformat(timespec="seconds"), "files": digests()}
    LOCK.write_text(json.dumps(lock, indent=1) + "\n", encoding="utf-8")
    print("frozen", lock["frozen_at"], len(lock["files"]), "files")


def run():
    lock = json.loads(LOCK.read_text())
    protocol = json.loads(PROTOCOL.read_text())
    if digests() != lock["files"]:
        sys.exit("The protocol, code or training data changed after the freeze.")
    if RESULT.exists():
        sys.exit("The confirmatory run already happened. Any further run is exploratory.")
    if not RESERVED.exists():
        from sources import RESERVED as reserved, download

        ((_, url),), about = reserved["comcat_2026"]
        raw = download(url)
        fetched = datetime.now(timezone.utc).isoformat(timespec="seconds")
        rows, dropped = [], 0
        for r in csv.DictReader(io.StringIO(raw.decode("utf-8"))):
            if not r["depth"] or not 0 <= float(r["depth"]) <= 700 or r["time"] >= protocol["window"]["end"]:
                dropped += 1
                continue
            rows.append([r[k] for k in ("id", "time", "latitude", "longitude", "depth", "mag")])
        rows.sort(key=lambda r: (r[1], r[0]))
        with RESERVED.open("w", encoding="utf-8", newline="") as stream:
            out = csv.writer(stream, lineterminator="\n")
            out.writerow(["id", "time", "latitude", "longitude", "depth", "mag"])
            out.writerows(rows)
        lock["retrieved_at"], lock["url"], lock["events"], lock["dropped"] = fetched, url, len(rows), dropped
        lock["reserved_sha256"] = hashlib.sha256(RESERVED.read_bytes()).hexdigest()
        lock["source"] = about
        LOCK.write_text(json.dumps(lock, indent=1) + "\n", encoding="utf-8")
        print(f"{len(rows)} reserved events, {dropped} dropped")
    subprocess.run(["cargo", "run", "--release", "--locked", "-p", "atlas", "--", "confirm", "data/confirm-2026.csv", protocol["window"]["end"]], cwd=RESEARCH, check=True)
    result = json.loads(RESULT.read_text())
    if digests() != lock["files"]:
        sys.exit("Frozen files changed during the run.")
    result["protocol"] = {"frozen_at": lock["frozen_at"], "retrieved_at": lock["retrieved_at"], "verdicts": judge(protocol, result)}
    RESULT.write_text(json.dumps(result, separators=(",", ":")) + "\n", encoding="utf-8")
    for v in result["protocol"]["verdicts"]:
        print("PASS" if v["passed"] else "no  ", v["id"], v["claim"])


def check():
    """The protocol, reserved data and verdicts never change. Code may move on."""
    lock = json.loads(LOCK.read_text())
    now = digests()
    if now["research/protocol.json"] != lock["files"]["research/protocol.json"]:
        sys.exit("The protocol differs from the one frozen before the reserved data arrived.")
    if RESULT.exists():
        result = json.loads(RESULT.read_text())
        assert lock["frozen_at"] < lock["retrieved_at"]
        assert hashlib.sha256(RESERVED.read_bytes()).hexdigest() == lock["reserved_sha256"]
        assert judge(json.loads(PROTOCOL.read_text()), result) == result["protocol"]["verdicts"]
    print("frozen", lock["frozen_at"], "retrieved", lock.get("retrieved_at", "not yet"))
    moved = sorted(k for k in set(now) | set(lock["files"]) if now.get(k) != lock["files"].get(k))
    if moved:
        print("changed since the freeze, so any new run is exploratory:", *moved, sep="\n  ")


if __name__ == "__main__":
    {"freeze": freeze, "run": run, "check": check}[sys.argv[1] if len(sys.argv) > 1 else "check"]()
