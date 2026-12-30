"""Verify that removing all origins from 1 January 2014 on leaves the new forecasts unchanged."""

import json
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
SRC = HERE / "src"
PREVIOUS = HERE.parent / "showcase/src"
LIB = HERE / "target/release/deps"
SCRATCH = ROOT / ".cache/residual/audit"


def compile_audit(tmp):
    # Add private accessors only to copies. The two earlier modules provide
    # the original six active features and the unperturbed/delayed masks.
    paths = [*SRC.glob("*.rs"), PREVIOUS / "inputs.rs", PREVIOUS / "forcing.rs"]
    extra = {
        "main.rs": """
#[allow(dead_code)]
mod inputs;
#[allow(dead_code)]
mod forcing;
mod trial { pub const SMALL: &str = ".cache/soon/small.csv"; }
mod study { pub fn last() -> f64 { crate::data::civil(2026,12,22) as f64 } }
""",
        "trigger.rs": """
impl Past {
    pub fn prefix(grid: &Grid, rows: &[Quake]) -> Self { Self::from_sorted(grid, rows) }
}
""",
        "inputs.rs": """
impl Record {
    pub fn prefix(grid: &Grid, rows: &[Quake]) -> Self { Self::make(grid, rows) }
}
""",
        "score.rs": """
pub fn conversion(h:usize,y:usize) -> f64 { cluster(h,y) }
""",
        "archive.rs": "mod future {\n" + (HERE / "audit.rs").read_text() + "\n}\n",
    }
    for path in paths:
        code = path.read_text()
        if path.name == "main.rs":
            code = re.sub(
                r'#\[path = "([^"]+)"\]',
                lambda m: "#[path = " + json.dumps(str((SRC / m[1]).resolve())) + "]",
                code,
            )
        (tmp / path.name).write_text(code + "\n" + extra.get(path.name, ""))
    args = [
        "rustc",
        "--test",
        "--edition=2021",
        "-C",
        "opt-level=3",
        "-L",
        f"dependency={LIB}",
        "-o",
        tmp / "check",
        tmp / "main.rs",
    ]
    for name in ("csv", "curved_patches", "serde", "serde_json", "makoto_learn"):
        choices = list(LIB.glob(f"lib{name}-*.rlib"))
        if not choices:
            raise ValueError(f"Build the locked release first. Missing {name}.")
        newest = max(choices, key=lambda p: (p.stat().st_mtime_ns, p.name))
        args.extend(["--extern", f"{name}={newest}"])
    subprocess.run(
        args,
        cwd=ROOT,
        check=True,
        env={**os.environ, "CARGO_MANIFEST_DIR": str(HERE)},
    )


def main():
    subprocess.run([sys.executable, HERE / "study.py", "check"], cwd=ROOT, check=True)
    SCRATCH.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(dir=SCRATCH) as name:
        tmp = Path(name)
        compile_audit(tmp)
        subprocess.run(
            [tmp / "check", "--exact", "archive::future::delete_future", "--nocapture"],
            cwd=ROOT,
            env={**os.environ, "PREFIX_AUDIT": str(tmp / "result.json")},
            check=True,
        )
        result = json.loads((tmp / "result.json").read_text())
    text = json.dumps(result, indent=2, allow_nan=False) + "\n"
    path = HERE / "results/prefix.json"
    if path.exists():
        if path.read_text() != text:
            raise ValueError("Future-deletion results changed")
    else:
        with path.open("x") as f:
            f.write(text)
    print(text)


if __name__ == "__main__":
    main()
