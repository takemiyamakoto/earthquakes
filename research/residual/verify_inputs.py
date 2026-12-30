"""Inventory the existing census without changing it. Run from project root."""

import hashlib
import json
import subprocess
import sys
from pathlib import Path

here = Path("research/residual")
cache = Path(".cache/showcase/v1")


def digest(path):
    with path.open("rb") as f:
        return hashlib.file_digest(f, "sha256").hexdigest()


def inventory():
    subprocess.run([sys.executable, "research/showcase/lock.py", "check"], check=True)
    subprocess.run([sys.executable, "research/showcase/release.py"], check=True)
    pin = cache / "pin/.deps/makoto"
    git = ["git", "-C", str(pin)]
    if (
        subprocess.check_output(git + ["status", "--short"])
        or subprocess.check_output(git + ["rev-parse", "HEAD"]).decode().strip()
        != "34c6addbe54fd512d2ae5daaf1976ceb3d33be471ddd9072ca2253d37d636da5"
    ):
        raise ValueError("incorrect pin")
    tables = json.loads(Path("research/showcase/inputs.json").read_text())["files"]
    out = {}

    def add(p, expected=None):
        check = digest(p)
        if expected and expected != check:
            raise ValueError(f"{p} differs")
        out[str(p)] = check

    for name in [
        "data/history.csv",
        "data/catalog.csv",
        "data/confirm-2026.csv",
        ".cache/soon/old.csv",
        ".cache/soon/small.csv",
        "data/reference/slab2.csv",
    ]:
        add(Path(name), tables[name]["sha256"])
    previous = json.loads(Path("research/showcase/results/recheck.json").read_text())[
        "derived"
    ]
    for name, check in previous.items():
        add(cache / name, check)
    for y in range(2000, 2027, 2):
        add(cache / f"steady-{y}.json")
        for h in (1, 7, 30):
            n = len(json.loads((cache / f"ledger-{h}-{y}.json").read_text()))
            for i in range(0, n, 24):
                add(cache / f"world-{h}-{y}-{i:03d}.zst")
    for name in (
        "research/showcase/SHA256SUMS",
        "research/showcase/results/choice.json",
    ):
        add(Path(name))
    return out


if __name__ == "__main__":
    files = inventory()
    path = here / "inputs.json"
    if sys.argv[1:] == ["record"]:
        with path.open("x") as f:
            json.dump(files, f, indent=2, sort_keys=True)
            f.write("\n")
    if json.loads(path.read_text()) != files:
        raise ValueError("Changed archive")
    print(len(files), "historical and verification files matched")
