"""Pins what the one scoring of 2014-2026 depends on.

    python3 -I lock.py make    # once, before the run; never overwrites
    python3 -I lock.py check

Every file is named with its SHA-256 digest: the plan, its amendments, the code,
the tables of delays, the catalogs, and the modules read from other studies.
"""
import hashlib
import json
import re
import sys
from datetime import datetime, timezone
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
LOCK = HERE / "lock.json"


def files():
    own = [HERE / n for n in ("PLAN.md", "AMENDMENT.md", "AMENDMENT-2.md", "Cargo.toml", "Cargo.lock", "delays.py", "sample.py", "lock.py")]
    code = sorted((HERE / "src").glob("*.rs"))
    read = {(p.parent / m).resolve() for p in code for m in re.findall(r'#\[path = "([^"]+)"\]', p.read_text())}
    delays = [ROOT / ".cache/late/delays" / n for n in ("listed-1.csv", "shares-2000.json", "shares-2026.json", "shares-wrong.json")]
    tables = [ROOT / n for n in ("data/history.csv", "data/catalog.csv", "data/confirm-2026.csv", ".cache/soon/small.csv", ".cache/soon/old.csv")]
    return [*own, *code, *sorted(read), *delays, *tables]


def digests():
    return {str(p.relative_to(ROOT)): hashlib.sha256(p.read_bytes()).hexdigest() for p in files()}


def main(task):
    if task == "make":
        if LOCK.exists() or (HERE / "results/final-1.json").exists():
            raise SystemExit("already locked or scored")
        out = dict(
            made=datetime.now(timezone.utc).isoformat(timespec="seconds"),
            chosen="aware",
            command="late final 1",
            compare=["aware over unchanged", "aware over large", "aware over aware with wrong shares"],
            cells="new cells",
            files=digests(),
        )
        LOCK.write_text(json.dumps(out, indent=1) + "\n")
    lock, now = json.loads(LOCK.read_text()), digests()
    changed = [k for k in lock["files"].keys() | now.keys() if lock["files"].get(k) != now.get(k)]
    print(f"{len(now)} files,", "all as locked" if not changed else f"changed: {sorted(changed)}")
    return bool(changed)


if __name__ == "__main__":
    sys.exit(main(sys.argv[1]))
