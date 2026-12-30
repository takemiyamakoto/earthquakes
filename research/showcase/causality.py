"""Compile a single future-deletion test against the locked rate code in a private test directory."""

import argparse
import json
import os
from pathlib import Path
import re
import subprocess
import tempfile

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
SOURCE = HERE / "src"
CACHE = ROOT / ".cache/showcase/v1"
DEPS = HERE / "target/release/deps"


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--boundaries",
        action="store_true",
        help="Check the three exceptional monthly rows instead",
    )
    audit = parser.parse_args().boundaries
    subprocess.run(["python3", HERE / "lock.py", "check"], check=True, cwd=ROOT)
    with tempfile.TemporaryDirectory(dir=CACHE) as name:
        tmp = Path(name)
        for path in SOURCE.glob("*.rs"):
            code = path.read_text()
            if path.name == "main.rs":
                code = re.sub(
                    r'#\[path = "([^"]+)"\]',
                    lambda m: "#[path = "
                    + json.dumps(str((SOURCE / m[1]).resolve()))
                    + "]",
                    code,
                )
            if audit and path.name == "census.rs":
                code += "\n" + (HERE / "boundaries.rs").read_text()
            if not audit and path.name == "inputs.rs":
                code += "\n" + (HERE / "causality.rs").read_text()
            if not audit and path.name == "forcing.rs":
                code += """
pub fn audit_prefix(mut all: Vec<Receiver>, start: f64) -> (Vec<Receiver>, usize) {
    let total = all.len();
    all.retain(|r| r.available <= start);
    let erased = total - all.len();
    (all, erased)
}
"""
            (tmp / path.name).write_text(code)
        args = [
            "rustc",
            "--edition=2021",
            "--test",
            tmp / "main.rs",
            "-L",
            f"dependency={DEPS}",
            "-o",
            tmp / "audit",
        ]
        if audit:
            args.extend(["-C", "opt-level=3"])
        for krate in ("csv", "curved_patches", "serde", "serde_json", "makoto_learn"):
            libs = list(DEPS.glob(f"lib{krate}-*.rlib"))
            if len(libs) != 1:
                raise ValueError("Expected a fresh locked release build for " + krate)
            args.extend(["--extern", f"{krate}={libs[0]}"])
        subprocess.run(
            args,
            check=True,
            cwd=ROOT,
            env={**os.environ, "CARGO_MANIFEST_DIR": str(HERE)},
        )
        result = subprocess.check_output(
            [
                tmp / "audit",
                "--exact",
                "census::monthly_boundaries"
                if audit
                else "inputs::erase_future_and_compare_forecasts",
            ],
            cwd=ROOT,
            text=True,
        )
        print(result)
        if "1 passed" not in result:
            raise ValueError("Missing test")
    print(
        (
            HERE / ("results/boundaries.json" if audit else "results/future-check.json")
        ).read_text()
    )


if __name__ == "__main__":
    main()
