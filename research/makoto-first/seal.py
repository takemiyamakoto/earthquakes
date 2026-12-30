"""One-time, development-only commitment for the conditional count and mark models."""

from datetime import datetime, timezone
import sys

from observations import (
    a,
    c,
    HERE,
    OLD,
    ROOT,
    CACHE,
    OUT,
    LOCK,
    DAYS,
    PERIOD,
    HISTORY,
    READ,
    SAVE,
    spatial,
)
from fit import TASKS
from evidence import path, select

FILES = (
    "PLAN.md",
    "PLAN.sha256",
    "settings.md",
    "observations.py",
    "history.py",
    "fit.py",
    "evaluate.py",
    "evidence.py",
    "census.cc",
    "seal.py",
    "pipeline.py",
    "test_first.py",
    "search/Cargo.lock",
    "search/Cargo.toml",
    "search/src/main.rs",
)


def components(y):
    return [CACHE / f"history-{y}.npz", *[CACHE / f"cases-{y}-{h}.npz" for h in DAYS]]


def estimates(y):
    return [
        *[path(h, y) for h in DAYS],
        *[OUT / f"fits/{y}-{task}.json" for task in TASKS],
    ]


def state():
    if a.digest(HERE / "PLAN.md") != (HERE / "PLAN.sha256").read_text().split()[0]:
        raise ValueError("Plan changed")
    files = [HERE / k for k in FILES]
    files.extend(
        [
            OLD / "SHA256SUMS",
            c.LOCK,
            a.HOME / "SHA256SUMS",
            a.DECISION,
            *spatial.CATALOGS,
            OUT / "dev.json",
        ]
    )
    for y in HISTORY + PERIOD["dev"]:
        files.extend(components(y))
        if y not in HISTORY:
            files.extend(estimates(y))
    return dict(
        **select(), digests={str(f.relative_to(ROOT)): a.digest(f) for f in files}
    )


def check():
    saved = READ(LOCK)
    saved.pop("utc")
    if saved != state():
        raise ValueError("Development seal differs")
    print("Verified", saved["choice"], a.digest(LOCK), flush=True)
    return saved["choice"]


def seal():
    if not LOCK.exists():
        if any(
            f.exists()
            for y in PERIOD["replay"] + PERIOD["extension"]
            for f in components(y) + estimates(y)
        ):
            raise ValueError("Later results exist")
        SAVE(LOCK, dict(utc=datetime.now(timezone.utc).isoformat(), **state()))
    check()


if __name__ == "__main__":
    {"check": check, "seal": seal}[sys.argv[1]]()
