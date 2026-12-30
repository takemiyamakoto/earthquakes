"""Create the choice once. All later replay commands verify it before running."""

import sys
import subprocess
from datetime import datetime, timezone

from archive import (
    HOME,
    ROOT,
    OLD,
    OUT,
    RAW,
    C,
    HORIZONS,
    PHASES,
    BLOCKS,
    DECISION,
    digest,
    read,
    save,
    path,
)
from model import select

INPUTS = HOME / "inputs.json"


def inventory():
    files = [
        OLD / "SHA256SUMS",
        OLD / "inputs.json",
        OLD / "results/choice.json",
        OLD / "independent.py",
    ]
    files += [
        RAW / f"{p}-{h}-{y}.bin"
        for p in ("background", "active", "delayed")
        for h in HORIZONS
        for y in BLOCKS
    ]
    return {str(p.relative_to(ROOT)): digest(p) for p in files}


def verify():
    subprocess.run([sys.executable, OLD / "release.py"], cwd=ROOT, check=True)
    subprocess.run([sys.executable, OLD / "study.py", "check"], cwd=ROOT, check=True)
    subprocess.run([sys.executable, OLD / "verify_inputs.py"], cwd=ROOT, check=True)
    save(INPUTS, inventory())
    print("Verified input ledger", digest(INPUTS), flush=True)


def payload():
    files = [
        HOME / p
        for p in (
            "archive.py",
            "score.py",
            "model.py",
            "metrics.cc",
            "study.py",
            "decision.py",
            "settings.md",
            "PLAN.md",
            "PLAN.sha256",
            "verify.py",
            "test_verify.py",
            "test_study.py",
            "directions/Cargo.lock",
            "directions/Cargo.toml",
            "directions/src/main.rs",
            "transfer/PLAN.md",
            "calibration/PLAN.md",
            "diagnosis/PLAN.md",
        )
    ]
    files.extend([INPUTS, OUT / "verification-dev.json"])
    for h in HORIZONS:
        for y in (2000, 2002) + PHASES["dev"]:
            for s in (0, 1):
                files.extend([path(h, y, s), C / f"fixed-{h}-{y}-{s}.npy"])
            if y < 2004:
                continue
            files.extend(
                [OUT / f"models/{h}-{y}-{p}.json" for p in ("dynamic", "fixed")]
            )
            files.append(OUT / f"gains/{h}-{y}.json")
    if digest(HOME / "PLAN.md") != (HOME / "PLAN.sha256").read_text().split()[0]:
        raise ValueError("Plan differs")
    return dict(
        select(),
        through=2013,
        sha256={str(p.relative_to(ROOT)): digest(p) for p in files},
    )


def check():
    locked = read(DECISION)
    locked.pop("utc")
    if payload() != locked:
        raise ValueError("Changed early data, code or plan")
    print("Locked", locked["chosen"], digest(DECISION), flush=True)
    return locked["chosen"]


def seal():
    if not DECISION.exists():
        for h in HORIZONS:
            for y in PHASES["replay"] + PHASES["extension"]:
                if (
                    any(C.glob(f"*-{h}-{y}-*"))
                    or any(OUT.glob(f"models/{h}-{y}-*"))
                    or any(path(h, y, s).exists() for s in (0, 1))
                    or (OUT / f"gains/{h}-{y}.json").exists()
                ):
                    raise ValueError("Late archive or fit already present")
        if read(INPUTS) != inventory():
            raise ValueError("Earlier input changed")
        data = payload()
        save(DECISION, dict(utc=datetime.now(timezone.utc).isoformat(), **data))
    check()


if __name__ == "__main__":
    {"check": check, "seal": seal, "inputs": verify}[sys.argv[1]]()
