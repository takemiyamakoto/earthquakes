"""Cold replay from full baseline grids and fitted rules, with no stored feature rows."""

import argparse
import hashlib
import os
import time

from decision import RESULTS, PERIODS, save
from pipeline import CACHE, HORIZONS, run


def digest(path):
    with path.open("rb") as f:
        return hashlib.file_digest(f, "sha256").hexdigest()


def wait(path, follow):
    while not path.is_file():
        if not follow:
            raise FileNotFoundError(path)
        time.sleep(30)


def replay(follow):
    verify = CACHE / "verify"
    verify.mkdir(exist_ok=True)
    hashes = {}
    # TemporaryDirectory would allow underscores. Use a validated numeric tag.
    tag = "cold-" + str(time.time_ns())
    base = verify / tag
    base.mkdir()
    os.environ["SHOWCASE_RECHECK"] = tag
    print("Empty feature and exposure cache", tag, flush=True)
    for phase, (first, last) in PERIODS.items():
        for y in range(first, last + 1, 2):
            for h in HORIZONS:
                wait(CACHE / f"ledger-{h}-{y}.json", follow)
                wait(RESULTS / f"checks/{y}-{h}.json", follow)
            run("pack", y)
            for h in HORIZONS:
                for name in [
                    f"ledger-{h}-{y}.json",
                    f"cells-{h}-{y}-0.bin",
                    f"cells-{h}-{y}-1.bin",
                ]:
                    first_copy = digest(CACHE / name)
                    if first_copy != digest(base / name):
                        raise ValueError("cold regeneration mismatch on " + name)
                    hashes[name] = first_copy
            print("Byte-identical ledgers and feature rows for", y, flush=True)
        if phase == "dev":
            wait(RESULTS / "development.json", follow)
            run("select")
        # Only score when the selected fit and original outputs exist.
        if phase == "warmup" and follow:
            continue
        for p in ["warmup", "dev"] if phase == "dev" and follow else [phase]:
            wait(RESULTS / "choice.json", follow)
            for h in HORIZONS:
                for prefix in ("scores", "issues"):
                    wait(RESULTS / f"{prefix}-{p}-{h}.json", follow)
            run("evaluate", p)
    manifest = {
        "derived": hashes,
        "replayed": {
            p.name: digest(p)
            for p in sorted(RESULTS.glob("*.json"))
            if p.name.startswith(("development", "issues-", "scores-"))
        },
    }
    save("recheck.json", manifest)
    print(
        "Replayed",
        len(hashes),
        "derived files and",
        len(manifest["replayed"]),
        "reports",
        flush=True,
    )
    # Only remove the private copies after byte comparison with their originals.
    for name in hashes:
        (base / name).unlink()
    base.rmdir()


if __name__ == "__main__":
    arguments = argparse.ArgumentParser(description=__doc__)
    arguments.add_argument(
        "--follow", action="store_true", help="Wait for an in-progress reproduction"
    )
    replay(arguments.parse_args().follow)
