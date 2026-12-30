"""Record what was fixed before 2014-25 was scored, and check it later."""

import hashlib
import json
import sys
from datetime import datetime, timezone

from events import CATALOGS, HERE, MODES, OUT, ROOT
from learners import ENGINE, ENGINE_SHA

LOCK = OUT / "choice.json"
CODE = ("PLAN.md", "events.py", "physics.py", "hourly.py", "rows.py", "learners.py", "develop.py", "score.py", "assess.py")
LOADERS = (
    "research/makoto-first/fit.py",
    "research/makoto-first/observations.py",
    "research/makoto-first/adaptive/records.py",
    "research/reliability-next/archive.py",
    "research/makoto-placement/search/src/main.rs",
)


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def state():
    files = [HERE / n for n in CODE] + [ROOT / n for n in LOADERS] + CATALOGS
    files += sorted((OUT / "physics").glob("*-20[01][02468].json")) + sorted((OUT / "fits").glob("*-20[01][02468].json"))
    early = [f for f in files if not f.name.endswith(("2014.json", "2016.json", "2018.json"))]
    assert digest(ENGINE) == ENGINE_SHA
    dev = json.loads((OUT / "develop.json").read_text())
    return dict(
        candidate="makoto",
        strength={m: dev[m]["choice"] for m in MODES},
        engine=ENGINE_SHA,
        files={str(f.relative_to(ROOT)): digest(f) for f in early},
    )


def verify():
    kept = json.loads(LOCK.read_text())
    now = state()
    for key in ("candidate", "strength", "engine", "files"):
        if kept[key] != now[key]:
            raise ValueError(f"{key} changed since the lock")
    return kept


if __name__ == "__main__":
    if sys.argv[1:] == ["lock"]:
        assert not LOCK.exists() and not (OUT / "replay.json").exists()
        LOCK.write_text(json.dumps(dict(at=datetime.now(timezone.utc).isoformat(timespec="seconds")) | state(), indent=1) + "\n")
    verify()
    print("locked", json.loads(LOCK.read_text())["at"], digest(LOCK))
