"""Recreate one development forecast, its fits and its monthly score in isolation."""

from pathlib import Path
from tempfile import TemporaryDirectory
import os
import subprocess
import shutil
import sys
import filecmp

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
CACHE = ROOT / ".cache/makoto-first/v1"


def clean(root):
    # Reuse only read-only upstream records and the pinned search binary.
    local = root / "research/makoto-first"
    local.mkdir(parents=True)
    cache = root / ".cache/makoto-first/v1"
    cache.mkdir(parents=True)
    (local / "results/fits").mkdir(parents=True)
    for name in ("observations.py", "fit.py", "history.py", "evaluate.py", "census.cc"):
        shutil.copyfile(HERE / name, local / name)
    for name in ("makoto-horizons", "reliability-next", "residual"):
        (local.parent / name).symlink_to(HERE.parent / name, target_is_directory=True)
    src = Path("search/target/release/marks")
    (local / src).parent.mkdir(parents=True)
    (local / src).symlink_to(HERE / src)
    env = dict(os.environ, PYTHONPATH=str(local), PYTHONDONTWRITEBYTECODE="1", JOBS="2")
    command = """
import history, observations as o, fit, evaluate
from concurrent.futures import ProcessPoolExecutor

with ProcessPoolExecutor(2) as pool:
    list(pool.map(history.prepare,(2008,2010,2012)))
    list(pool.map(o.prepare,[(h,y) for y in (2008,2010) for h in o.DAYS]))
    list(pool.map(fit.run,[(2012,k) for k in fit.TASKS]))
evaluate.build()
evaluate.run((30,2012))
"""
    subprocess.run(
        [sys.executable, "-B", "-c", command], cwd=local, env=env, check=True
    )
    files = [*cache.glob("*.npz"), *(local / "results/fits").glob("*.json")]
    if len(files) != 13:
        raise ValueError(files)
    for dest in files:
        if dest.is_symlink() or not filecmp.cmp(
            dest, ROOT / dest.relative_to(root), shallow=False
        ):
            raise ValueError("Reconstruction mismatch " + dest.name)
    print("All 13 rebuilt files matched the original records byte for byte.")


if __name__ == "__main__":
    with TemporaryDirectory(dir=CACHE, prefix="rebuild-") as tmp:
        clean(Path(tmp))
