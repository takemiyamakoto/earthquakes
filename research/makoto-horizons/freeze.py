"""Create the historical development seal once, then require an exact match."""

from datetime import datetime, timezone
import sys
from common import (
    OUT,
    HERE,
    ROOT,
    OLD,
    CACHE,
    LOCK,
    HISTORY,
    PERIOD,
    DAYS,
    read,
    save,
    digest,
)
from spatial import CATALOGS
from judge import select
from learn import HEADS

FILES = (
    "PLAN.md",
    "PLAN.sha256",
    "settings.md",
    "common.py",
    "learn.py",
    "spatial.py",
    "replay.py",
    "census.cc",
    "judge.py",
    "freeze.py",
    "test_study.py",
    "shapes/Cargo.toml",
    "shapes/Cargo.lock",
    "shapes/src/main.rs",
)


def state():
    if digest(HERE / "PLAN.md") != (HERE / "PLAN.sha256").read_text().split()[0]:
        raise ValueError("Plan differs")
    paths = [HERE / s for s in FILES]
    paths.extend(
        [
            OLD / "SHA256SUMS",
            OLD / "inputs.json",
            OLD / "results/choice.json",
            OUT / "dev.json",
            *CATALOGS,
        ]
    )
    for y in HISTORY + PERIOD["dev"]:
        paths.extend([CACHE / f"mass-{y}.npz", CACHE / f"spatial-{y}.npz"])
        if y in PERIOD["dev"]:
            paths.extend(OUT / f"fits/{y}-{k}.json" for k in HEADS)
            paths.extend(CACHE / f"replay-{h}-{y}.npz" for h in DAYS)
    return dict(**select(), sha256={str(f.relative_to(ROOT)): digest(f) for f in paths})


def check():
    choice = read(LOCK)
    choice.pop("utc")
    if state() != choice:
        raise ValueError("Development data, rules or choice changed")
    print("Verified", choice["winner"], digest(LOCK), flush=True)
    return choice["winner"]


def seal():
    if not LOCK.exists():
        for y in PERIOD["replay"] + PERIOD["extension"]:
            if (
                any((OUT / "fits").glob(f"{y}-*.json"))
                or any(CACHE.glob(f"replay-*-{y}.npz"))
                or any((CACHE / f"{k}-{y}.npz").exists() for k in ("mass", "spatial"))
            ):
                raise ValueError("Later inputs or results already exist")
        save(LOCK, dict(utc=datetime.now(timezone.utc).isoformat(), **state()))
    check()


if __name__ == "__main__":
    {"seal": seal, "check": check}[sys.argv[1]]()
