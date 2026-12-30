"""Inventory the fixed historical inputs to the showcase replay, offline.

Only the explicitly enumerated files may be opened. No experiment, directory
walk, fetch, cache refresh, or user-supplied manifest path is used.
"""

import argparse
import hashlib
import json
from pathlib import Path
import sys


HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
MANIFEST = HERE / "inputs.json"
YEARS = range(2000, 2027, 2)
PARTS = ("lean", "m40 old quiet recent weigh", "m40 old quiet")

# Number of rows in spots-{h}-2026-1.json, from the 1996 block onward.
# Each hit plus six integration controls. This is part of each lookup key.
ROWS = {
    1: (
        18228,
        15855,
        19901,
        18711,
        24598,
        29141,
        28252,
        35686,
        23156,
        23240,
        22904,
        23891,
        25732,
        24535,
        25445,
        13797,
    ),
    7: (
        18200,
        15771,
        19866,
        18655,
        24556,
        29099,
        28112,
        35588,
        23051,
        23198,
        22820,
        23856,
        25599,
        24472,
        25382,
        13643,
    ),
    30: (
        18018,
        15491,
        19719,
        18277,
        24367,
        28749,
        27867,
        35357,
        22848,
        23030,
        22638,
        23555,
        25368,
        24150,
        25109,
        12873,
    ),
}

# atlas/src/world.rs::pair(measured(past)), one pre-window mixture per
# even year starting in 2000. The upstream DefaultHasher keys identify the
# files on this platform. Their contents are independently pinned by SHA-256.
WORLDS = (
    "ebe38a5982b037aa",
    "252b2b5a5c55cab6",
    "7d4e3b5f864bf519",
    "28c3466e6c78c052",
    "4a48a0d4e8c926fa",
    "d0e78375271d1bfa",
    "320459de04ad5a6b",
    "796dc717d003671a",
    "d8f1b6b2b36cbfde",
    "bfe644c751cd4d48",
    "7acf8803376ac700",
    "941fb5e5bfca5804",
    "43d63637232e52ca",
    "a93c889dadcff5fb",
)


def archive():
    """The draws, pre-window fits, trial records and predictions in archive.rs."""
    for h, counts in ROWS.items():
        yield f"research/soon/results/{h}.json"
        yield f".cache/next/spots-{h}-2026-1.json"
        for y, n in zip(range(1996, 2027, 2), counts, strict=True):
            for p in PARTS:
                # The original development fits through 2012 have hard links
                # under .cache/soon. trial::old opens those first.
                base = "next" if p == "lean" and y > 2012 else "soon"
                yield f".cache/{base}/{p}-{h}-{y}-{n}-1.json"
                if h == 30 and p != "lean":
                    if 1998 <= y <= 2024:
                        yield f".cache/soon/joint trials-{p}-30-{y}-2026-1.json"
                    if y >= 2000:
                        yield f".cache/soon/60 from old, exact-{p}-30-{y}-1.json"
                    continue
                if y < 2000:
                    continue
                features = 20 if p == "lean" else 26
                for k in range(1 if p == "lean" else 4):
                    extra = f", trees {k * 1000}" if k else ""
                    key = f"four forests, {features} features-{p}{extra}-{h}-{y}-{n}-1.json"
                    yield f".cache/{base}/{key}"
                    yield f".cache/soon/60 from old, exact, {key}"
            if y >= 2000:
                for kind in ("cells", "live"):
                    yield f".cache/soon/60 from old, {kind}-{h}-{y}-1.json"
    for p in PARTS[1:]:
        yield f".cache/soon/60 from old, exact at 30, joint, 16 forests-{p}-2026-1.json"


def paths():
    yield from (
        "data/history.csv",
        "data/catalog.csv",
        "data/confirm-2026.csv",
        "data/reference/slab2.csv",
        ".cache/soon/small.csv",
        ".cache/soon/old.csv",
        ".cache/sources/gcmt/jan76_dec20.ndk",
        ".cache/loading/later.ndk",
        ".cache/showcase/v1/ETOPO5.DAT",
        ".cache/outlook/proximity-c493edd8a07e3cbb.json",
        ".cache/soon/regions-2026-false-1.json",
        ".cache/soon/proximity-1973-3.95-476450-1.json",
        ".cache/soon/proximity-1973-4.75-145494-1.json",
    )
    for y, key in zip(YEARS, WORLDS, strict=True):
        yield f".cache/worlds/{key}.json"
        for name in ("flat", "outlook-model"):
            yield f".cache/outlook/windows/{y}/{name}.json"
    yield from archive()


def local(root, name):
    path = root
    for part in Path(name).parts:
        path = path / part
        if path.is_symlink():
            raise ValueError(f"symlink in {name}")
    return path


def selected(root, name):
    """Follow trial::old's precedence, allowing a clean export without links."""
    key = Path(name).name
    if name.startswith((".cache/next/", ".cache/soon/")) and key.startswith(
        ("spots-", "lean-", "four forests, 20 features-lean-")
    ):
        first = local(root, f".cache/soon/{key}")
        if first.exists():
            return first
        return local(root, f".cache/next/{key}")
    return local(root, name)


def inventory(root):
    files, problems = {}, []
    for name in sorted(paths()):
        if name in files:
            raise ValueError(f"duplicate prerequisite {name}")
        try:
            path = selected(root, name)
            if not path.is_file():
                raise ValueError(f"missing {name}")
            with path.open("rb") as f:
                sha = hashlib.file_digest(f, "sha256").hexdigest()
            files[name] = {"bytes": path.stat().st_size, "sha256": sha}
        except (OSError, ValueError) as exc:
            problems.append(str(exc))
    return files, problems


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    group = parser.add_mutually_exclusive_group()
    group.add_argument("--check", action="store_true", help="verify the pinned inventory (default)")
    group.add_argument("--write", action="store_true", help="create a new inventory once")
    args = parser.parse_args()
    if MANIFEST.is_symlink() or (args.write and MANIFEST.exists()):
        parser.error("refusing to replace or follow inputs.json")
    if not args.write and not MANIFEST.is_file():
        parser.error("no pinned inputs.json")
    files, problems = inventory(ROOT)
    info = {"format": 1, "files": files}
    if not args.write:
        expected = json.loads(MANIFEST.read_text(encoding="utf-8"))
        if info != expected:
            previous = expected["files"]
            problems += [f"changed {key}" for key in files if files[key] != previous.get(key)]
            if (
                set(paths()) != set(previous)
                or set(info) != set(expected)
                or expected["format"] != 1
            ):
                problems.append("manifest schema or input path set differs")
    if problems:
        for issue in problems[:20]:
            print(issue, file=sys.stderr)
        sys.exit(f"{len(problems)} prerequisite problems. See PREPARE.md.")
    if args.write:
        with MANIFEST.open("x", encoding="utf-8", newline="\n") as f:
            json.dump(info, f, indent=2, sort_keys=True)
            f.write("\n")
    size = sum(entry["bytes"] for entry in files.values())
    print(
        f"{len(files):,} historical inputs, {size:,} bytes, SHA-256 {'pinned' if args.write else 'verified'}"
    )


if __name__ == "__main__":
    main()
