"""Execute the fixed analysis phases. Never replace a saved comparison."""

from pathlib import Path
from datetime import datetime, timezone
import hashlib
import json
import os
import subprocess
import sys

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
OUT = HERE / "results"
CACHE = ROOT / ".cache/residual/v1"
CHOICE = OUT / "choice.json"
BINARY = HERE / "target/release/residual"
PERIODS = {"dev": 2012, "replay": 2024, "extension": 2026}
CANDIDATES = ("geometry", "geometry-local", "deep", "deep-local")
H = (1, 7, 30)


def digest(p):
    with p.open("rb") as f:
        return hashlib.file_digest(f, "sha256").hexdigest()


def read(p):
    return json.loads(p.read_text())


def put(path, v):
    text = json.dumps(v, indent=2, allow_nan=False) + "\n"
    if path.exists():
        if text != path.read_text():
            raise ValueError(f"Mismatch in {path}")
    else:
        with path.open("x") as f:
            f.write(text)


def select(dev):
    return max(CANDIDATES, key=lambda key: dev["1"]["gains"][key])


def payload():
    files = [
        HERE / k
        for k in (
            "Cargo.lock",
            "Cargo.toml",
            "PLAN.md",
            "PLAN.sha256",
            "verify_inputs.py",
            "inputs.json",
            "study.py",
            "independent.py",
            "decision.py",
        )
    ]
    files += sorted((HERE / "src").glob("*.rs"))
    files += [
        HERE / "diagnosis" / p
        for p in ("decompose.py", "hinges.py", "PLAN.md", "HINGES.md", "develop.json")
    ]
    files += [
        ROOT / "research/showcase" / p
        for p in ("src/metrics.rs", "SHA256SUMS", "results/choice.json")
    ]
    files += [ROOT / "research/atlas/src" / p for p in ("grid.rs", "geo.rs", "data.rs")]
    files += [OUT / "independent-dev.json"]
    if digest(HERE / "PLAN.md") != (HERE / "PLAN.sha256").read_text().split()[0]:
        raise ValueError("Dated plan changed")
    dev = {}
    for h in H:
        n = 0
        totals = {}
        for y in range(2000, 2014, 2):
            files += [
                CACHE / f"{key}-{h}-{y}.bin"
                for key in ("active", "delayed", "background")
            ]
            if y < 2004:
                continue
            files += [
                OUT / f"models/{h}/{y}/{part}.json" for part in ("background", "active")
            ]
            file = OUT / f"gains-{h}-{y}.json"
            files.append(file)
            data = read(file)
            n += data["events"]
            for k, v in data["gains"].items():
                totals[k] = totals.get(k, 0.0) + v
        dev[str(h)] = {"events": n, "gains": {k: v / n for k, v in totals.items()}}
    return dict(
        chosen=select(dev),
        through=2013,
        development=dev,
        sha256={str(p.relative_to(ROOT)): digest(p) for p in files},
    )


def seal(record=False):
    if not record and not CHOICE.is_file():
        raise ValueError("Missing choice")
    if record and not CHOICE.exists():
        for y in range(2014, 2027, 2):
            for h in H:
                if (
                    (OUT / f"models/{h}/{y}").exists()
                    or (OUT / f"gains-{h}-{y}.json").exists()
                    or any(CACHE.glob(f"*-{h}-{y}.bin"))
                ):
                    raise ValueError(f"Found a later output in {y}")
        subprocess.run(
            [sys.executable, "research/residual/verify_inputs.py"], check=True
        )
        actual = payload()
        put(CHOICE, dict(utc=datetime.now(timezone.utc).isoformat(), **actual))
    else:
        actual = payload()
    saved = read(CHOICE)
    saved.pop("utc")
    if actual != saved:
        raise ValueError("Development or code changed")
    print("Choice", actual["chosen"], digest(CHOICE), flush=True)


def command(parts):
    print(*parts, flush=True)
    subprocess.run(parts, check=True, cwd=ROOT)


def run(phase, steps):
    through = PERIODS[phase]
    if phase != "dev" or "score" in steps:
        seal()
    if phase == "extension" and not (OUT / "scores-replay-1.json").exists():
        raise ValueError("Run the main comparison before the extension")
    for step in steps:
        if step == "independent":
            command([sys.executable, "-B", HERE / "independent.py", phase])
        elif step == "diagnose" and phase != "dev":
            file = HERE / "diagnosis" / (phase + ".json")
            command(
                [sys.executable, "-B", HERE / "diagnosis/hinges.py", phase]
                + ([] if file.exists() else ["--record"])
            )
        elif step in {"build", "fit", "score"}:
            for h in H:
                command([BINARY, step, str(h), str(through)])
        else:
            raise ValueError(step)


if __name__ == "__main__":
    os.chdir(ROOT)
    os.environ.setdefault("ATLAS_THREADS", "6")
    os.environ["OPENBLAS_NUM_THREADS"] = os.environ["VECLIB_MAXIMUM_THREADS"] = "1"
    mode = sys.argv[1]
    if mode in ("seal", "check"):
        seal(mode == "seal")
    elif mode in PERIODS:
        default = ["build", "fit", "independent"]
        if mode != "dev":
            default.extend(["diagnose", "score"])
        run(mode, sys.argv[2:] or default)
    else:
        sys.exit("expected dev, seal, check, replay or extension")
