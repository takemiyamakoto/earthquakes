"""Development record and one-time choice lock for the cross-scale experiment."""

from datetime import datetime, timezone
from itertools import product
import sys

import fields as f
import report as summary
import run

PLAN = "645cb32f40910889c3027a836e335af3857ba1727f2c0242ba82ccf8a992abb6"


def fingerprints(files):
    return {str(p.relative_to(f.ROOT)): f.data.digest(p) for p in sorted(files)}


def inputs():
    files = [
        f.PREV / p
        for p in (
            "SHA256SUMS",
            "inputs.json",
            "archive.py",
            "model.py",
            "directions/Cargo.lock",
            "directions/Cargo.toml",
            "directions/src/main.rs",
        )
    ]
    files.extend([f.data.OLD / "independent.py", f.data.OLD / "SHA256SUMS"])
    for y in f.data.BLOCKS:
        for h in (1, *f.H):
            days = f.data.ledger(h, y)
            files.append(f.data.SHOWCASE / f"ledger-{h}-{y}.json")
            files.extend(
                f.data.SHOWCASE / f"world-{h}-{y}-{i:03d}.zst"
                for i in range(0, len(days), 24)
            )
            if h != 1:
                files.extend(
                    f.data.RAW / f"{part}-{h}-{y}.bin"
                    for part in ("background", "active", "delayed")
                )
                if y >= 2004:
                    files.append(f.data.C / f"scores-{h}-{y}.npz")
    files.extend(
        f.ROOT / f"data/{p}.csv" for p in ("history", "catalog", "confirm-2026")
    )
    files.extend(f.data.OUT / f"{p}.json" for p in f.data.PHASES)
    files.extend(f.data.OLD / f"results/scores-{p}-30.json" for p in f.data.PHASES)
    digests = fingerprints(files)
    f.data.save(f.HERE / "inputs.json", digests)
    print("Read-only inputs", len(digests), flush=True)


def payload():
    if f.data.digest(f.HERE / "PLAN.md") != PLAN:
        raise ValueError("Plan changed")
    files = [
        f.HERE / p
        for p in (
            "PLAN.md",
            "PLAN.sha256",
            "fields.py",
            "learn.py",
            "run.py",
            "native.py",
            "allocation.cc",
            "report.py",
            "study.py",
            "test_scale.py",
            "inputs.json",
        )
    ]
    files += [f.OUT / "dev.json", f.OUT / "verification.json"]
    for y in (2000, 2002, *f.data.PHASES["dev"]):
        if y >= 2004:
            files.append(f.OUT / f"model-{y}.json")
        for h in f.H:
            files.append(f.getpath(h, y))
            if y >= 2004:
                files.append(run.path(h, y))
    selection = summary.winner(f.data.read(f.OUT / "dev.json"))
    return dict(**selection, through=2013, files=fingerprints(files))


def check():
    saved = f.data.read(f.LOCK)
    del saved["utc"]
    fresh = payload()
    if saved != fresh:
        raise ValueError("Changed selection, methods or development outputs")
    print("Locked", fresh["choice"], f.data.digest(f.LOCK), flush=True)


def seal():
    if not f.LOCK.exists():
        for y, h in product(f.data.PHASES["replay"] + f.data.PHASES["extension"], f.H):
            if any(
                p.exists()
                for p in [f.getpath(h, y), run.path(h, y), f.OUT / f"model-{y}.json"]
            ):
                raise ValueError("Historical forecasts already generated")
        f.data.save(
            f.LOCK, dict(utc=datetime.now(timezone.utc).isoformat(), **payload())
        )
    check()


def phase(p):
    if p != "dev":
        check()
    out = summary.report(p)
    for h, row in out.items():
        for name, record in row.items():
            print(p, h, name, {k: round(v, 6) for k, v in record["gains"].items()})
    if p == "dev":
        print(summary.winner(out))
    elif p == "extension":
        ans = summary.decision()
        f.data.save(f.OUT / "decision.json", ans)
        print(ans)


if __name__ == "__main__":
    p = sys.argv[1]
    if p in f.data.PHASES:
        phase(p)
    else:
        {"inputs": inputs, "seal": seal, "check": check}[p]()
