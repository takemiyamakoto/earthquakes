"""Check the portable research record offline. Optionally build a local ZIP after verification."""

from pathlib import Path
import argparse
import hashlib
import math
import subprocess
import sys
import shutil
from tempfile import TemporaryDirectory
import zipfile
from viewer import read, render
from ledger import render as tables, headline

HERE = Path(__file__).resolve().parent
MANIFEST = HERE / "SHA256SUMS"
REQUIRED = set(
    """
README.md LICENSE RUN.md JOURNAL.md PROSPECTIVE.md PLAN.md PLAN.sha256
DISPLAY.md DISPLAY.sha256 SCORING.sha256 CLIPPING.md CLIPPING.sha256 SETTINGS.md
search/Cargo.toml search/Cargo.lock search/src/main.rs
results/choice.json results/summary.md results/weekly.json results/replay.json
results/extension.json results/verdict.json results/cities.json results/linear.json
results/profiles.json results/clipping.json results/offsets.json results/elevation.png results/terrain.md
origins.py allocation.py assessment.py score_place.py learn_place.py seal.py test_score.py
neighbors.py offsets.py test_model.py viewer.py release.py ledger.py profiles.py recheck.py
clipping.py examples.py cities.py index.html page.in page.css page.js check-file.cjs
initial/SCORING.sha256 initial/score_place.py initial/test_score.py
reference/study-six.sha256sum reference/replay.json reference/extension.json
threshold/SHA256SUMS query/SHA256SUMS verification/SHA256SUMS chance/SHA256SUMS clock/SHA256SUMS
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


def validate(path, entries):
    base = path.parent
    for line in path.read_text().splitlines():
        value, name = line.split("  ", 1)
        target = (base / name).resolve()
        if (
            not target.is_relative_to(base)
            or entries[target.relative_to(HERE).as_posix()] != value
        ):
            raise ValueError(name)


def check_report(entries):
    if not __debug__:
        raise ValueError("Assertions required")
    if headline() not in (HERE / "README.md").read_text():
        raise ValueError("Summary table")
    for f in REQUIRED:
        if f.endswith(("sha256", "SHA256SUMS")):
            validate(HERE / f, entries)
    if (
        entries["results/choice.json"]
        != "ad939025f6f0e4769a937d3eafbf65aa2d9bebb92414d63303c6ea47cf754338"
    ):
        raise ValueError("Selection lock")
    for name, expected in read("results/choice")["state"]["digests"].items():
        if name.startswith("research/makoto-placement/") and "/target/" not in name:
            assert entries[name.split("/", 2)[2]] == expected
    assert read("query/checks")["modelSHA256"] == entries["results/fits/2026.json"]
    clip = read("results/clipping")
    groups = read("results/profiles")
    for phase, rows in clip.items():
        paper = read("results/" + phase)
        for h, r in rows.items():
            for field, x in r["total"].items():
                assert math.isclose(
                    sum(b[field] for b in r["blocks"].values()), x, abs_tol=1e-10
                )
            for k in ("ridge", "makoto"):
                delta = sum(
                    (a["methods"][k]["gain"] - a["methods"]["sequence"]["gain"])
                    * a["events"]
                    for a in paper[h].values()
                )
                assert math.isclose(delta, r["total"][k], abs_tol=1e-8)
            for mode, row in paper[h].items():
                v = groups[phase][h][mode]
                a = v["splits"]
                for f, x in a["all"].items():
                    assert math.isclose(a["quiet"][f] + a["active"][f], x, abs_tol=1e-7)
                assert a["outside"]["gain"] == 0 and a["all"]["events"] == row["events"]
                for k in ("regional", "quarters"):
                    group_rows = v["checks"][k]
                    assert sum(r[0] for r in group_rows) == row["events"]
                    for i, ref in enumerate(v["checks"]["against"]):
                        assert math.isclose(
                            sum(line[i + 1] for line in group_rows),
                            row["methods"][ref]["change"] * row["events"],
                            abs_tol=1e-7,
                        )
    # The unmodified audit expects the two earlier tables in a sibling study.
    from verification import aggregates, review

    previous = "reference/study-six.sha256sum"
    assert (
        entries[previous]
        == read("results/choice")["state"]["digests"][
            "research/makoto-local/SHA256SUMS"
        ]
    )
    z = read("verification/verified")
    review.validate(z)
    with TemporaryDirectory() as temp:
        out = Path(temp) / "placement/results"
        prior = Path(temp) / "makoto-local/sequence/results"
        out.mkdir(parents=True)
        prior.mkdir(parents=True)
        for filename in ("replay.json", "extension.json", "verdict.json"):
            shutil.copyfile(HERE / "results" / filename, out / filename)
            if filename != "verdict.json":
                expected = (
                    entries["reference/" + filename] + "  sequence/results/" + filename
                )
                assert expected in (HERE / previous).read_text().splitlines()
                shutil.copyfile(HERE / "reference" / filename, prior / filename)
        aggregates.verify(out, review.METHODS, z["clock"])
    print(review.summary(z))
    for args in (
        ["threshold/review.py"],
        ["chance/review.py"],
        ["clock/sensitivity.py", "review"],
    ):
        subprocess.run([sys.executable, "-B", *args], cwd=HERE, check=True)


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
    if sum(n.startswith("results/fits/") for n in entries) != 7:
        raise ValueError("Missing fits")
    if tables() != (HERE / "results/summary.md").read_text():
        raise ValueError("Summary differs from the saved scores")
    if render() != (HERE / "index.html").read_text():
        raise ValueError("Embedded results differ from the release")
    check_report(entries)
    print(
        "Verified",
        len(entries),
        "files including 7 rolling fits and the embedded results.",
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
            meta = zipfile.ZipInfo("Makoto Placement/" + name)
            meta.compress_type = zipfile.ZIP_DEFLATED
            meta.external_attr = 0o100644 << 16
            z.writestr(meta, (HERE / name).read_bytes())
    with zipfile.ZipFile(out) as z:
        for name, expected in entries.items():
            if digest(z.read("Makoto Placement/" + name)) != expected:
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
