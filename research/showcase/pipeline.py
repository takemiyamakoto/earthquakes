"""Run immutable retrospective blocks from the repository root, or follow an existing census."""

import argparse
import datetime as dt
import json
import os
from pathlib import Path
import resource
import subprocess
import sys
import time

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
BIN = HERE / "target/release/showcase"
CACHE = ROOT / ".cache/showcase/v1"
HORIZONS = (1, 7, 30)


def run(*args, executable=BIN):
    started = dt.datetime.now(dt.timezone.utc)
    before = resource.getrusage(resource.RUSAGE_CHILDREN)
    tick = time.monotonic()
    print(started, Path(executable).name, *args, flush=True)
    command = [str(executable), *map(str, args)]
    status = subprocess.run(command, cwd=ROOT, check=False).returncode
    elapsed = time.monotonic() - tick
    after = resource.getrusage(resource.RUSAGE_CHILDREN)
    label = " ".join([Path(executable).name, *map(str, args)]).replace(str(ROOT) + "/", "")
    row = dict(
        command=label,
        utc=started.isoformat(),
        status=status,
        seconds=elapsed,
        user=after.ru_utime - before.ru_utime,
        kernel=after.ru_stime - before.ru_stime,
        maxChildRSSBytes=after.ru_maxrss * (1 if sys.platform == "darwin" else 1024),
    )
    print(json.dumps(row), flush=True)
    with (CACHE / "timing.jsonl").open("a") as f:
        print(json.dumps(row), file=f)
    if status:
        raise SystemExit(f"Step failed with {status}. See log for {label}")


def grid_done(year):
    start = dt.date(year, 1, 1)
    end = dt.date(year + 2, 1, 1) if year < 2026 else dt.date(2026, 12, 22)
    for h in HORIZONS:
        n = (end - start).days // h
        for i in range(0, n, 24):
            if not (CACHE / f"world-{h}-{year}-{i:03}.zst").is_file():
                return False
    return True


def train(start, last, follow):
    if not follow:
        run("trees", last)
        run("census", start, last, 0)
    for y in range(start, last + 1, 2):
        while not grid_done(y):
            if not follow:
                raise ValueError(f"census incomplete in {y}")
            time.sleep(30)
        run("pack", y)
        run("train", min(y + 2, last))


def main():
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument(
        "phase", choices=["reproduce", "develop", "seal", "replay", "extension", "check"]
    )
    ap.add_argument(
        "--follow", action="store_true", help="Pack and train while a separate census runs"
    )
    args = ap.parse_args()
    os.chdir(ROOT)
    os.environ.setdefault("ATLAS_THREADS", "8")
    CACHE.mkdir(parents=True, exist_ok=True)
    if args.phase == "reproduce":
        for h in HORIZONS:
            run("reproduce", h)
    elif args.phase == "develop":
        train(2000, 2012, args.follow)
        run("select")
    elif args.phase == "seal":
        run("research/showcase/prereqs.py", "--check", executable=sys.executable)
        run("research/showcase/lock.py", "seal", executable=sys.executable)
    elif args.phase == "check":
        run("research/showcase/lock.py", "check", executable=sys.executable)
        run("train", 2026, "check")
        for phase in ("warmup", "dev", "replay", "extension"):
            run("evaluate", phase)
    else:
        run("research/showcase/lock.py", "check", executable=sys.executable)
        if args.phase == "replay":
            run("evaluate", "warmup")
            run("evaluate", "dev")
            train(2014, 2024, args.follow)
        else:
            train(2026, 2026, args.follow)
        run("evaluate", args.phase)


if __name__ == "__main__":
    main()
