"""Check the portable research record offline. Optionally build a local ZIP after verification."""

from pathlib import Path
import argparse
import hashlib
import math
import subprocess
import sys
import zipfile
from viewer import read, render
from ledger import render as tables
from snapshot import rates, fixtures

HERE = Path(__file__).resolve().parent
MANIFEST = HERE / "SHA256SUMS"
REQUIRED = set(
    """
README.md LICENSE RUN.md JOURNAL.md PROSPECTIVE.md
PLAN.md PLAN.sha256 DISPLAY.md DISPLAY.sha256 STABILITY.md STABILITY.sha256
index.html page.css page.in page.js viewer.py check-view.js check-view.py check-file.cjs
adjust.py snapshot.py clean.py capture.py base.mjs test_adjust.py
wide.js wide.py world.py check-wide.cjs results/world.json
ledger.py release.py test_local.py stability.py regional.py
micro.py sources.json settings.md kernel.py compare.py drive.py decide.py localdata.py
search/Cargo.toml search/Cargo.lock search/src/main.rs
results/choice.json results/coverage.json results/dev.json results/replay.json results/extension.json
results/summary.md results/verdict.json results/compare-regional.json results/stability.json
results/snapshot.json results/receipt.json results/epicenters.json results/elevation.png results/terrain.md
audit/README.md audit/PLAN.sha256 audit/review.py audit/replay.json audit/extension.json
sequence/README.md sequence/results/replay.json sequence/results/extension.json sequence/SHA256SUMS
weekly/README.md weekly/maps.json weekly/results.json weekly/SHA256SUMS
neighborhood/README.md neighborhood/panel.json neighborhood/SHA256SUMS
point/query.py point/SHA256SUMS occurrence/README.md occurrence/lock.sha256
""".split()
)


def digest(data):
    return hashlib.sha256(data).hexdigest()


def inventory():
    for p in sorted(HERE.rglob("*")):
        relative = p.relative_to(HERE)
        if any(
            part
            in {"target", ".ruff_cache", ".pytest_cache", "__pycache__", ".DS_Store"}
            for part in relative.parts
        ):
            continue
        if p == MANIFEST or p.suffix in {".pyc", ".pyo"} or p.is_dir():
            continue
        if p.is_symlink() or not p.is_file():
            raise ValueError(relative)
        yield relative.as_posix(), digest(p.read_bytes())


def check_report():
    lines = [
        line
        for line in (HERE / "README.md").read_text().splitlines()
        if line.startswith(("| 2014–25 |", "| 2026 |"))
    ]
    wanted = []
    for phase in ("replay", "extension"):
        seq = read("sequence/results/" + phase)
        for mode in ("revised", "delayed"):
            for h in ("1", "7", "30"):
                z = seq[mode][h]
                keys = (
                    "halfMakoto",
                    "sequence-half-ridge",
                    "sequence-half-cart",
                    z["target"],
                )
                values = [
                    "2014–25" if phase == "replay" else "2026",
                    mode.title(),
                    h,
                    f"{z['events']:,}",
                ]
                values.extend(f"{z['methods'][k]['gain']:+.6f}" for k in keys)
                wanted.append("| " + " | ".join(values) + " |")
    if lines != wanted:
        raise ValueError("Sequence table")
    model = read("sequence/results/model-2026")
    unit = model["history"]["rules"][2]["relu"]["units"][0]
    if (
        model["groups"][2] != [0, 1, 6, 7]
        or unit != {"w": [1, 0, 0, -1], "b": 1.728515625}
        or round(model["history"]["makoto"][2]["alpha"][0], 6) != 0.054052
    ):
        raise ValueError("Example rule")
    for name in ["PLAN", "DISPLAY", "STABILITY"]:
        if (
            digest((HERE / (name + ".md")).read_bytes())
            != (HERE / (name + ".sha256")).read_text().split()[0]
        ):
            raise ValueError(name)
    lock = read("results/choice")
    if (
        lock["choice"] != "half"
        or digest((HERE / "results/choice.json").read_bytes())
        != "47bf88a20e4dea73f5bdff5bb4f50e5414fb8cf44016fb15f4f796a062b854e1"
    ):
        raise ValueError("Model choice")
    for name, value in lock["digests"].items():
        if name.startswith("research/makoto-local/"):
            if (
                digest(
                    (HERE / name.removeprefix("research/makoto-local/")).read_bytes()
                )
                != value
            ):
                raise ValueError(name)
    for sub in ("point", "weekly", "neighborhood", "sequence"):
        root = HERE / sub
        for entry in (root / "SHA256SUMS").read_text().splitlines():
            expected, name = entry.split("  ", 1)
            if digest((root / name).read_bytes()) != expected:
                raise ValueError(sub, name)
    snap = read("results/snapshot")
    receipt = read("results/receipt")
    if (
        digest((HERE / "results/receipt.json").read_bytes())
        != snap["source"]["receipt"]
        or digest((HERE / "results/fits/2026.json").read_bytes()) != snap["model"]
    ):
        raise ValueError("Snapshot source")
    if not all(
        receipt["since"]
        <= event[0]
        < receipt["cut"]
        <= receipt["received"]
        < receipt["issue"]
        < "2027"
        for event in receipt["events"]
    ):
        raise ValueError("Origin times")
    if (
        len(receipt["events"]) != receipt["rows"]
        or len({r[-1] for r in receipt["events"]}) != receipt["rows"]
    ):
        raise ValueError("Receipt count")
    for h in (1, 7, 30):
        q, base, extra = rates(h)
        if not (
            0 < q < 1
            and len(base) == sum(snap["widths"])
            and all(math.isfinite(x) and x > 0 for x in (*base, *extra.values()))
        ):
            raise ValueError("Rates")
        total = math.fsum(extra.get(i, x) for i, x in enumerate(base))
        if (
            abs(total - snap["days"][str(h)]["expected"]) > 1e-6
            or abs(math.fsum(base) - snap["source"]["days"][str(h)]["expected"]) > 1e-6
        ):
            raise ValueError("Float32 export")
    for f in fixtures():
        if not (0 < f["chance"] < 1 and 0 < f["experimentalM3Chance"] < 1):
            raise ValueError("Query")
    record = read("results/stability")
    for phase, collection in record.items():
        reference = read("sequence/results/" + phase)
        for mode, x in collection.items():
            for key, v in x["methods"].items():
                orig = reference[mode]["7"]["methods"][key]
                if abs(v["change"] - orig["difference"]) > 1e-12:
                    raise ValueError(key)
                if (
                    phase == "replay"
                    and max(
                        abs(a - b)
                        for a, b in zip(
                            v["ranges"]["joint3"], orig["regionQuarter"], strict=True
                        )
                    )
                    > 1e-11
                ):
                    raise ValueError("Resampling")
    for script in (
        "sequence/verify.py",
        "weekly/verify_weekly.py",
        "neighborhood/checks.py",
        "occurrence/review.py",
        "audit/review.py",
    ):
        subprocess.run([sys.executable, "-B", str(HERE / script)], check=True, cwd=HERE)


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
    if sum(n.startswith("results/fits/") for n in entries) != 9:
        raise ValueError("Missing fits")
    if sum(n.startswith("sequence/results/model-") for n in entries) != 8:
        raise ValueError("Missing sequence fits")
    if tables() != (HERE / "results/summary.md").read_text():
        raise ValueError("Summary differs from the saved scores")
    if render() != (HERE / "index.html").read_text():
        raise ValueError("Embedded results differ from the release")
    check_report()
    print(
        "Verified",
        len(entries),
        "files including 9 main fits, 8 sequence fits and the embedded results.",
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
            meta = zipfile.ZipInfo("Makoto Local/" + name)
            meta.compress_type = zipfile.ZIP_DEFLATED
            meta.external_attr = 0o100644 << 16
            z.writestr(meta, (HERE / name).read_bytes())
    with zipfile.ZipFile(out) as z:
        for name, expected in entries.items():
            if digest(z.read("Makoto Local/" + name)) != expected:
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
