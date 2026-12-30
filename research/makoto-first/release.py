"""Check the portable research record offline. Optionally build a local ZIP after verification."""

from pathlib import Path
import argparse
import hashlib
from view import read, render
from ledger import render as tables
import zipfile

HERE = Path(__file__).resolve().parent
MANIFEST = HERE / "SHA256SUMS"
REQUIRED = {
    "README.md",
    "LICENSE",
    "PLAN.md",
    "PLAN.sha256",
    "settings.md",
    "RUN.md",
    "JOURNAL.md",
    "PROSPECTIVE.md",
    "VIEW.md",
    "VIEW.sha256",
    "TRACE.md",
    "TRACE.sha256",
    "DELETION.md",
    "DELETION.sha256",
    "DISPLAY.md",
    "index.html",
    "page.in",
    "page.css",
    "page.js",
    "view.py",
    "check-view.py",
    "check-view.js",
    "check-file.cjs",
    "ledger.py",
    "history.py",
    "fit.py",
    "observations.py",
    "census.cc",
    "evaluate.py",
    "evidence.py",
    "pipeline.py",
    "seal.py",
    "test_first.py",
    "clean.py",
    "deletion.py",
    "explain.py",
    "relief.py",
    "scenes.py",
    "release.py",
    "search/Cargo.toml",
    "search/Cargo.lock",
    "search/src/main.rs",
    "results/choice.json",
    "results/dev.json",
    "results/replay.json",
    "results/extension.json",
    "results/summary.md",
    "results/verdict.json",
    "results/trace.json",
    "results/probability.json",
    "results/scenes.json",
    "results/deletion.json",
    "results/relief.json",
    "why/README.md",
    "why/SHA256SUMS",
    "why/bridge.json",
    "why/results.json",
    "calibration/README.md",
    "calibration/lock.json",
    "calibration/tables.md",
    "calibration/tails.json",
    "calibration/extension-scores.json",
    "calibration/replay-scores.json",
    "adaptive/README.md",
    "adaptive/SHA256SUMS",
    "adaptive/results/choice.json",
    "adaptive/results/corrected/selection.json",
    "adaptive/results/corrected/decision.json",
    "adaptive/results/corrected/dev.json",
    "adaptive/results/corrected/replay.json",
    "adaptive/results/corrected/extension.json",
    "adaptive/results/attribution.json",
    "audit/README.md",
    "audit/SHA256SUMS",
    "audit/dev-aggregate.json",
    "audit/dev-issues.json",
    "audit/replay-aggregate.json",
    "audit/replay-issues.json",
    "audit/extension-aggregate.json",
    "audit/extension-issues.json",
    "groups/README.md",
    "groups/blocks.json",
    "groups/groups.json",
    "groups/check.py",
    "reversal/README.md",
    "reversal/results.json",
    "reversal/checks.py",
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


def check_report():
    """Match the three hand-written tables to unrounded archived results."""
    records = []
    for line in (HERE / "README.md").read_text().splitlines():
        if (
            line.startswith("| ")
            and line[2].isdigit()
            or line.startswith("| Partial 2026")
        ):
            records.append([s.strip() for s in line.strip("|").split("|")])
    if len(records) != 24:
        raise ValueError("Missing report rows")
    keys = (
        "priorRidge",
        "priorCart",
        "oldMakoto",
        "halfRidge",
        "halfCart",
        "halfMakoto",
    )
    for i, phase in enumerate(("replay", "extension")):
        block = read("results/" + phase)
        regional = read("adaptive/results/corrected/" + phase)
        period = ("2014–25", "2026")[i]
        for j, days in enumerate(("1", "7", "30")):
            for k, mode in enumerate(("revised", "delayed")):
                data = block[days][mode]
                sample = records[18 + 3 * i + j]
                if sample[:2] != [("2014–25", "Partial 2026")[i], days] or sample[
                    2:
                ] != [f"{data[field]:,}" for field in ("issues", "events", "occupied")]:
                    raise ValueError(sample)
                methods = data["methods"]
                values = [methods[key]["gain"] for key in keys]
                values.append(regional[mode][days]["gains"]["local-makoto"])
                row = records[6 * i + 2 * j + k]
                if row[:3] != [period, mode.title(), days] or any(
                    float(s.replace("−", "-")) != round(v, 6)
                    for s, v in zip(row[3:], values, strict=True)
                ):
                    raise ValueError(row, values)
                row = records[12 + 2 * j + k]
                if row[:2] != [days, mode.title()] or any(
                    float(s.replace("−", "-")) != round(methods["oldMakoto"][key], 5)
                    for s, key in zip(
                        row[2 + i].split(" / "), ("brierSaved", "logGain"), strict=True
                    )
                ):
                    raise ValueError(
                        row,
                        [
                            methods["oldMakoto"][key]
                            for key in ("brierSaved", "logGain")
                        ],
                    )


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
    if sum(n.startswith("results/fits/") for n in entries) != 27:
        raise ValueError("Missing fits")
    if sum(n.startswith("adaptive/results/model-") for n in entries) != 9:
        raise ValueError("Missing adaptive fits")
    if tables() != (HERE / "results/summary.md").read_text():
        raise ValueError("Summary differs from the saved scores")
    if render() != (HERE / "index.html").read_text():
        raise ValueError("Embedded results differ from the release")
    check_report()
    print(
        "Verified",
        len(entries),
        "files including 27 main fits, 9 adaptive fits and the embedded results.",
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
            meta = zipfile.ZipInfo("Makoto First/" + name)
            meta.compress_type = zipfile.ZIP_DEFLATED
            meta.external_attr = 0o100644 << 16
            z.writestr(meta, (HERE / name).read_bytes())
    with zipfile.ZipFile(out) as z:
        for name, expected in entries.items():
            if digest(z.read("Makoto First/" + name)) != expected:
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
