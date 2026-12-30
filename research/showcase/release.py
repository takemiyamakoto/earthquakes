"""Check the portable research record offline. Optionally build a local ZIP after verification."""

from pathlib import Path
import argparse
import hashlib
import json
import zipfile

HERE = Path(__file__).resolve().parent
MANIFEST = HERE / "SHA256SUMS"
REQUIRED = {
    "README.md",
    "JOURNAL.md",
    "PLAN.md",
    "PROSPECTIVE.md",
    "parents-all.json",
    "replay/index.html",
    "replay/Sora.woff2",
    "replay/OFL.txt",
    "replay/frames.js",
    "tides/viewer.html",
    "results/forecast.svg",
    "results/summary.md",
    "results/choice.json",
    "results/verdict.json",
    "results/recheck.json",
    "results/independent.json",
    "results/future-check.json",
    "results/benchmark.json",
    "results/boundaries.json",
    "results/split.json",
    "tides/results/verdict.json",
    "detection/results/waveforms.json",
    "ocean/results/stress-results.json",
}


def digest(data):
    return hashlib.sha256(data).hexdigest()


def inventory():
    for p in sorted(HERE.rglob("*")):
        relative = p.relative_to(HERE)
        if any(
            part in {"target", "__pycache__", ".DS_Store"} for part in relative.parts
        ):
            continue
        if p == MANIFEST or p.suffix in {".pyc", ".pyo"} or p.is_dir():
            continue
        if p.is_symlink() or not p.is_file():
            raise ValueError(relative)
        yield relative.as_posix(), digest(p.read_bytes())


def verify():
    # No hidden cache or compiled program is needed for this check.
    entries = {}
    for line in MANIFEST.read_text().splitlines():
        expected, name = line.split("  ", 1)
        p = (HERE / name).resolve()
        if (
            name in entries
            or not p.is_relative_to(HERE)
            or digest(p.read_bytes()) != expected
        ):
            raise ValueError("Unexpected file or content " + name)
        entries[name] = expected
    if not REQUIRED.issubset(entries):
        raise ValueError("Missing record " + str(REQUIRED.difference(entries)))
    if sum(n.startswith("results/rules/") for n in entries) != 702:
        raise ValueError("Missing rules")
    raw = (HERE / "replay/frames.js").read_text()
    export = json.loads(raw.removeprefix("const ATLAS=").removesuffix(";\n"))
    if export["verdict"] != json.loads((HERE / "results/verdict.json").read_text()):
        raise ValueError("Embedded verdict differs")
    for h in ("1", "7", "30"):
        if export["scores"][h] != json.loads(
            (HERE / f"results/scores-replay-{h}.json").read_text()
        ):
            raise ValueError(h)
    print(
        "Verified", len(entries), "files, including 702 rules and the embedded scores."
    )
    return entries


def package(out, entries):
    out = out.resolve()
    if out.is_relative_to(HERE):
        raise ValueError("Choose a ZIP path outside the release")
    with zipfile.ZipFile(
        out, "x", compression=zipfile.ZIP_DEFLATED, compresslevel=7
    ) as z:
        for name in sorted([*entries, MANIFEST.name]):
            meta = zipfile.ZipInfo("Seismic Atlas/" + name)
            meta.compress_type = zipfile.ZIP_DEFLATED
            meta.external_attr = 0o100644 << 16
            z.writestr(meta, (HERE / name).read_bytes())
    with zipfile.ZipFile(out) as z:
        for name, expected in entries.items():
            if digest(z.read("Seismic Atlas/" + name)) != expected:
                raise ValueError(name)
    print(out, out.stat().st_size, "bytes", digest(out.read_bytes()))


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--record", action="store_true", help="Create the original checksum file once"
    )
    parser.add_argument(
        "--zip", type=Path, help="Write a new offline ZIP outside this directory"
    )
    args = parser.parse_args()
    if args.record:
        current = dict(inventory())
        if not REQUIRED.issubset(current):
            raise ValueError(REQUIRED.difference(current))
        with MANIFEST.open("x") as log:
            for name, value in current.items():
                print(value + "  " + name, file=log)
    release = verify()
    if args.zip:
        package(args.zip, release)
