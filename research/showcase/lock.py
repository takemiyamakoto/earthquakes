"""Commit to one design before later model comparisons. No publication."""

from pathlib import Path
import datetime as dt
import hashlib
import json
import sys

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
RESULTS = HERE / "results"
CHOICE = RESULTS / "choice.json"


def digest(p):
    with p.open("rb") as f:
        return hashlib.file_digest(f, "sha256").hexdigest()


def payload():
    dev = json.loads((RESULTS / "development.json").read_text())
    a = dev["development"][0]["gains"]
    chosen = "physical" if a["physical"] - a["history"] > 0.001 else "history"
    if dev["chosen"] != chosen:
        raise ValueError("wrong candidate")
    files = [
        HERE / p
        for p in (
            "setup.sh",
            "build.sh",
            "Cargo.toml",
            "Cargo.lock",
            "PLAN.md",
            "relief.json",
            "lock.py",
            "results/development.json",
            "inputs.json",
            "decision.py",
            "pipeline.py",
            "prereqs.py",
            "clean.py",
        )
    ]
    # Presentation is downstream of all scored results.
    files += sorted(p for p in (HERE / "src").glob("*.rs") if p.name != "display.rs")
    files += [ROOT / "scripts/setup-makoto.sh"]
    for study in ["patches", "atlas", "soon", "outlook"]:
        files += sorted((ROOT / "research" / study / "src").rglob("*.rs"))
    files += [ROOT / "model/src/geometry.rs"]
    for h in [1, 7, 30]:
        for y in range(2002, 2013, 2):
            found = sorted((RESULTS / "rules" / str(h) / str(y)).glob("*.json"))
            if len(found) != 18:
                raise ValueError(f"incomplete development fit {y} {h}")
            files += found
    plan = (HERE / "PLAN.sha256").read_text().split()[0]
    if plan != digest(HERE / "PLAN.md"):
        raise ValueError("plan mismatch")
    return dict(
        chosen=chosen,
        plan=plan,
        through=2013,
        files={str(p.relative_to(ROOT)): digest(p) for p in files},
    )


def main():
    actual = payload()
    if sys.argv[1] == "seal" and not CHOICE.exists():
        late = any(
            (RESULTS / "rules" / str(h) / str(y)).exists()
            for h in (1, 7, 30)
            for y in range(2014, 2027, 2)
        )
        scored = any(
            any(RESULTS.glob(f"{kind}-{phase}-*.json"))
            for kind in ("scores", "issues")
            for phase in ("replay", "extension")
        )
        if late or scored:
            raise ValueError("later models or scores already exist")
        with CHOICE.open("x") as f:
            stamp = dt.datetime.now(dt.timezone.utc).isoformat()
            json.dump(dict(utc=stamp, **actual), f, indent=2)
            f.write("\n")
    stored = json.loads(CHOICE.read_text())
    stored.pop("utc")
    if stored != actual:
        raise ValueError("analysis lock mismatch")
    print(digest(CHOICE), actual["chosen"])


if __name__ == "__main__":
    main()
