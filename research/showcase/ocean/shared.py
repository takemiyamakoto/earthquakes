"""Pinned local inputs for an exploratory study, separate from site and forecast."""
from pathlib import Path
import hashlib
import os
import json
import subprocess
import sys
import numpy as np

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
CACHE = ROOT / ".cache/showcase/v1/ocean"
CACHE.mkdir(parents=True, exist_ok=True)
RESULTS = CACHE/"replay" if os.environ.get("OCEAN_VERIFY", "1")!="0" else HERE/"results"
RESULTS.mkdir(exist_ok=True)
PRIOR = ROOT / "research/loading"
RAW = ROOT / ".cache/loading"
sys.path.insert(0, str(ROOT))
NAMES = ("M2", "S2", "K1", "O1")
HOURS = np.array([12.420601, 12., 23.934470, 25.819342])
OMEGA = 2 * np.pi / (HOURS * 3600)
DRAWS = 1999
SEED = 309721
DATES = ("1993-10-08", "1995-04-20", "2016-04-15", "2016-09-10", "2016-10-09",
         "2020-07-26", "2021-07-20")


def sha(path):
    with path.open("rb") as f:
        return hashlib.file_digest(f, "sha256").hexdigest()


def dump(path, data):
    path.write_text(json.dumps(data, sort_keys=True, indent=2, allow_nan=False,
                               default=lambda x: x.tolist()) + "\n")


def read(path):
    return json.loads(path.read_text())


def as_complex(a):
    a = np.asarray(a)
    return a[..., 0] + 1j*a[..., 1]


def pair(z):
    return np.stack([z.real, z.imag], axis=-1)


def check_inputs(fetch=False):
    plan = sha(HERE/"PLAN.md")
    if plan != (HERE/"PLAN.sha256").read_text().split()[0]:
        raise ValueError("ocean plan changed")
    src = read(HERE/"sources.json")
    for name, exp in src["prior_sha256"].items():
        if sha(ROOT/name) != exp:
            raise ValueError(f"prior source changed {name}")
    for name, meta in src["inputs"].items():
        p = CACHE/name
        if fetch and not p.exists():
            tmp = p.with_suffix(p.suffix+".download")
            subprocess.run(["curl", "-fsSL", "--max-time", "120", "--retry", "2",
                            meta["url"], "-o", str(tmp)], check=True)
            if sha(tmp) != meta["sha256"]:
                raise ValueError(f"changed upstream archive, keep pinned copy of {name}")
            tmp.rename(p)
        if sha(p) != meta["sha256"]:
            raise ValueError(f"input changed {name}")
    return dict(plan_sha256=plan, sources_sha256=sha(HERE/"sources.json"))


if __name__ == "__main__":
    print(check_inputs(fetch="--fetch" in sys.argv))
