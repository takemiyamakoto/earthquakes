"""Rebuild all three 2026 fits and the complete census in an empty scratch tree."""

from pathlib import Path
import filecmp
import os
import shutil
import subprocess
import sys
import tempfile

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
CACHE = ROOT / ".cache/makoto-horizons/v1"


def run(root):
    dest = root / "research/makoto-horizons"
    cache = root / ".cache/makoto-horizons/v1"
    cache.mkdir(parents=True)
    dest.mkdir(parents=True)
    for rel in ("data", "research/reliability-next", ".cache/soon"):
        (root / rel).symlink_to(ROOT / rel, target_is_directory=True)
    for f in CACHE.glob("*.npz"):
        if f.name.startswith(("mass-", "spatial-", "replay-")) and "2026" not in f.name:
            os.link(f, cache / f.name)
    # Supply only prior results, the sealed procedures and the compiled search.
    for f in [
        *HERE.glob("*.py"),
        *(HERE / d for d in ("PLAN.md", "PLAN.sha256", "settings.md", "census.cc")),
        *(HERE / "shapes").glob("Cargo.*"),
        HERE / "shapes/src/main.rs",
        *(HERE / "results" / k for k in ("choice.json", "replay.json", "dev.json")),
        *(HERE / "results/fits").glob("*.json"),
    ]:
        if "2026" in f.name:
            continue
        new = dest / f.relative_to(HERE)
        new.parent.mkdir(exist_ok=True, parents=True)
        shutil.copyfile(f, new)
    binary = "shapes/target/release/shapes"
    (dest / binary).parent.mkdir(exist_ok=True, parents=True)
    (dest / binary).symlink_to(HERE / binary)
    env = dict(os.environ, PYTHONPATH=str(dest), PYTHONDONTWRITEBYTECODE="1", JOBS="3")
    for proc, phase in [
        ("spatial", "extension"),
        ("common", "extension"),
        ("learn", "extension"),
        ("replay", "extension"),
        ("judge", "extension"),
        ("judge", "verdict"),
    ]:
        subprocess.run(
            [sys.executable, dest / (proc + ".py"), phase],
            check=True,
            cwd=root,
            env=env,
        )
    files = [
        *cache.glob("*2026*.npz"),
        *(dest / "results/fits").glob("2026-*.json"),
        dest / "results/extension.json",
        dest / "results/verdict.json",
    ]
    assert len(files) == 10
    for f in files:
        if f.is_symlink() or not filecmp.cmp(
            f, ROOT / f.relative_to(root), shallow=False
        ):
            raise ValueError(f.name)
    print("All ten reconstructed extension records match byte for byte.")


if __name__ == "__main__":
    with tempfile.TemporaryDirectory(dir=CACHE, prefix="clean-") as tmp:
        run(Path(tmp))
