"""Check the portable research record offline. Optionally build a local ZIP after verification."""

from pathlib import Path
import argparse
import hashlib
from view import render
from tables import render as tables
import zipfile

HERE = Path(__file__).resolve().parent
MANIFEST = HERE / "SHA256SUMS"
REQUIRED = {
    "README.md",
    "JOURNAL.md",
    "LICENSE",
    "RUN.md",
    "PLAN.md",
    "PLAN.sha256",
    "settings.md",
    "PROSPECTIVE.md",
    "index.html",
    "page.in",
    "page.js",
    "page.css",
    "VIEW.md",
    "VIEW.sha256",
    "SENSITIVITY.md",
    "SENSITIVITY.sha256",
    "TRACE.md",
    "TRACE.sha256",
    "results/choice.json",
    "results/verdict.json",
    "results/dev.json",
    "results/extension.json",
    "results/replay.json",
    "results/summary.md",
    "results/trace.json",
    "results/scenes.json",
    "results/sensitivity.json",
    "references/README.md",
    "references/inputs.json",
    "references/references.json",
    "references/area.json",
    "references/development-2008.json",
    "ridge/README.md",
    "ridge/SHA256SUMS",
    "ridge/refits.json",
    "ridge/flat.json",
    "ridge/attribution.json",
    "ridge/increments.json",
    "ridge/contrast.json",
    "scale/README.md",
    "scale/results/choice.json",
    "scale/results/decision.json",
    "scale/results/replay.json",
    "scale/results/extension.json",
    "scale/results/verification.json",
    "scale/results/control.json",
    "scale/results/summary.md",
    "guard/README.md",
    "guard/dev.json",
    "guard/replay.json",
    "guard/extension.json",
    "guard/verdict.json",
    "audit/README.md",
    "audit/deletion.json",
    "audit/padding.json",
    "audit/dev.json",
    "audit/replay.json",
    "audit/extension.json",
    "audit/pooled-dev.json",
    "audit/pooled-replay.json",
    "audit/pooled-extension.json",
    "explain/README.md",
    "explain/results.json",
    "explain/pieces.json",
    "check-view.py",
    "check-view.js",
    "check-file.cjs",
    "clean.py",
    "freeze.py",
    "shapes/Cargo.toml",
    "shapes/Cargo.lock",
    "shapes/src/main.rs",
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
    if sum(n.startswith("results/fits/") for n in entries) != 30:
        raise ValueError("Missing fits")
    if sum(n.startswith("scale/results/model-") for n in entries) != 12:
        raise ValueError("Missing cross-horizon fits")
    if tables() != (HERE / "results/summary.md").read_text():
        raise ValueError("Summary differs from the saved scores")
    if render() != (HERE / "index.html").read_text():
        raise ValueError("Embedded results differ from the release")
    print(
        "Verified",
        len(entries),
        "files including 30 main fits, 12 cross-horizon fits and the embedded results.",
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
            meta = zipfile.ZipInfo("Makoto Horizons/" + name)
            meta.compress_type = zipfile.ZIP_DEFLATED
            meta.external_attr = 0o100644 << 16
            z.writestr(meta, (HERE / name).read_bytes())
    with zipfile.ZipFile(out) as z:
        for name, expected in entries.items():
            if digest(z.read("Makoto Horizons/" + name)) != expected:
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
