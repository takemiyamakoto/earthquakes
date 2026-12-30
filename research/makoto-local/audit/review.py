"""Check audit scope, input identity and recorded tolerances without a scientific stack."""

from datetime import date
import hashlib
import json
from pathlib import Path
import sys

HERE = Path(__file__).resolve().parent
STUDY = HERE.parent
ROOT = STUDY.parents[1]
CACHE = ROOT / ".cache/makoto-local/v1"
PRIOR = ROOT / ".cache/makoto-first/v1"
PERIODS = {
    "dev": [2010, 2012],
    "replay": list(range(2014, 2026, 2)),
    "extension": [2026],
}
MODES = ("revised", "delayed")
TOL = 1e-6


def need(ok, what):
    if not ok:
        raise ValueError(what)


def sha(path):
    with path.open("rb") as f:
        return hashlib.file_digest(f, "sha256").hexdigest()


def read(path):
    return json.loads(path.read_bytes())


def phase(label, digest, actual):
    lock = STUDY / "results/choice.json"
    checks = read(HERE / f"{label}.json")
    need(checks["phase"] == label and checks["plan"] == digest, "wrong audit record")
    need(checks["lock"] == (None if label == "dev" else sha(lock)), "choice seal")
    lock_files = read(lock)["digests"]
    rows = checks["blocks"]
    need(list(rows) == list(map(str, PERIODS[label])), "block list")
    support = peak = spatial = earlier = 0.0
    total = 0
    nonempty = 0
    for y, block in rows.items():
        fit = STUDY / f"results/fits/{y}.json"
        need(sha(fit) == block["fit"], "fit digest")
        model = read(fit)
        need(model["year"] == int(y) and model["task"] == "local", "fit date")
        need(0 <= block["spatialError"] < TOL, "neighborhoods")
        spatial = max(spatial, block["spatialError"])
        need(list(block["issues"]) == ["1", "7", "30"], "horizons")
        for h, r in block["issues"].items():
            need(r["stamp"] == (date(int(y), 1, 1) - date(1970, 1, 1)).days, "issue")
            need(0 <= r["occupied"] <= r["events"], "labels")
            need(list(r["checks"]) == list(MODES), "missing scenario")
            file = CACHE / f"new-{h}-{y}.npz"
            ref = PRIOR / f"scores-{h}-{y}.npz"
            if label == "dev":
                need(
                    lock_files[str(file.relative_to(ROOT))] == r["digest"],
                    "development digest",
                )
            if actual:
                need(
                    sha(file) == r["digest"] and sha(ref) == r["control"], "score tapes"
                )
            for mode, values in r["checks"].items():
                total += 1
                need(0 <= values["events"] <= r["events"], "supported events")
                nonempty += int(values["events"] > 0)
                for key in ("supported", "shifted"):
                    need(
                        0 <= values[key] <= r["checks"]["revised"][key] <= 130392,
                        "support",
                    )
                vector = values["maxByMethod"]
                need(len(vector) == 21 and vector[:9] == [0] * 9, "control mismatch")
                need(max(vector) == values["error"], "maximum error")
                need(
                    all(
                        0 <= v < TOL
                        for v in [
                            *vector,
                            values["earlierError"],
                            values["supportError"],
                        ]
                    ),
                    "tolerance",
                )
                support = max(support, values["supportError"])
                earlier = max(earlier, values["earlierError"])
                peak = max(peak, values["error"])
    need(total == 6 * len(PERIODS[label]), "coverage")
    print(
        f"{label}  {total} grids  {total * 21} models  {nonempty} grids with supported events  peak {peak:.4g}  old {earlier:.4g}  support {support:.4g}  geometry {spatial:.4g}"
    )


def main():
    plan = sha(HERE / "PLAN.md")
    need(plan == (HERE / "PLAN.sha256").read_text().split()[0], "plan")
    for key in PERIODS:
        phase(key, plan, sys.argv[1:] == ["tapes"])


if __name__ == "__main__":
    main()
