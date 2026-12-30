"""Rebuild the 2026 extension in an empty directory, including all six fits."""

from pathlib import Path
import tempfile
import os
import subprocess
import shutil
import filecmp
import sys

HOME = Path(__file__).resolve().parent
ROOT = HOME.parents[1]
CACHE = ROOT / ".cache/reliability-next/v1"


def rebuild(path):
    workspace = path / "research/reliability-next"
    cache = path / ".cache/reliability-next/v1"
    cache.mkdir(parents=True)
    workspace.mkdir(parents=True)
    # Reuse only upstream inputs, past archives and the compiled pinned search.
    for link in ("data", "research/residual", ".cache/residual"):
        (path / link).symlink_to(ROOT / link, target_is_directory=True)
    for f in CACHE.iterdir():
        if f.suffix in (".zst", ".npy") and "2026" not in f.name:
            os.link(f, cache / f.name)  # zstd skips symbolic links
    for f in HOME.rglob("*"):
        name = f.relative_to(HOME)
        if not f.is_file() or "target" in name.parts:
            continue
        if name.parts[0] == "results" and (
            "2026" in f.name
            or f.name
            in (
                "extension.json",
                "verification-extension.json",
                "verdict.json",
                "scenes.json",
                "placement.json",
                "audit.json",
                "summary.md",
            )
        ):
            continue
        if f.suffix not in (
            ".py",
            ".json",
            ".cc",
            ".md",
            ".sha256",
            ".rs",
            ".toml",
            ".lock",
        ):
            continue
        (workspace / name).parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(f, workspace / name)
    binary = "directions/target/release/directions"
    (workspace / binary).parent.mkdir(parents=True)
    (workspace / binary).symlink_to(HOME / binary)
    env = dict(
        os.environ, PYTHONPATH=str(workspace), PYTHONDONTWRITEBYTECODE="1", REFIT="1"
    )
    for program, step in (
        ("archive", "extension"),
        ("model", "extension"),
        ("verify", "extension"),
        ("score", "extension"),
        ("report", "extension"),
        ("report", "verdict"),
    ):
        print(program, step, flush=True)
        subprocess.run(
            [sys.executable, workspace / (program + ".py"), step],
            env=env,
            cwd=path,
            check=True,
        )
    files = [f for f in cache.iterdir() if "2026" in f.name]
    files.extend(
        f
        for f in (workspace / "results").rglob("*.json")
        if "2026" in f.name or "extension" in f.name or f.name == "verdict.json"
    )
    if len(files) != 30:
        raise ValueError(files)
    for f in files:
        if f.is_symlink() or not filecmp.cmp(
            f, ROOT / f.relative_to(path), shallow=False
        ):
            raise ValueError(f)
    print(
        "Identical extension, 30 reconstructed files including six fits and the decision."
    )


if __name__ == "__main__":
    with tempfile.TemporaryDirectory(dir=CACHE, prefix="clean-") as root:
        rebuild(Path(root))
