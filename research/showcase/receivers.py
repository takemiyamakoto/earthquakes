"""Verify the pinned 60 Standard CMT files offline. Fetch only missing 2021–25 files on request."""

from pathlib import Path
import argparse
import hashlib
import json
import urllib.request

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
BASE = "https://www.ldeo.columbia.edu/~gcmt/projects/CMT/catalog/NEW_MONTHLY"
MONTHS = "jan feb mar apr may jun jul aug sep oct nov dec".split()


def verify(data, record):
    if (
        len(data) != record["bytes"]
        or hashlib.sha256(data).hexdigest() != record["sha256"]
    ):
        raise ValueError("Source differs from the archived Standard CMT release")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--fetch", action="store_true")
    args = parser.parse_args()
    months = json.loads((HERE / "gcmt-months.json").read_text())["inputs"]
    path = ".cache/loading/later.ndk"
    out = ROOT / path
    sources = out.parent / "gcmt"
    if args.fetch:
        sources.mkdir(parents=True, exist_ok=True)
    combined = bytearray()
    for year in range(2021, 2026):
        for m in MONTHS:
            name = f"{m}{year % 100:02}.ndk"
            local = sources / name
            item = months[name]
            url = f"{BASE}/{year}/{name}"
            if item["url"] != url:
                raise ValueError("Unexpected monthly source")
            if args.fetch and not local.exists():
                with urllib.request.urlopen(url, timeout=90) as response:
                    body = response.read(item["bytes"] + 1)
                verify(body, item)
                with local.open("xb") as f:
                    f.write(body)
            body = local.read_bytes()
            verify(body, item)
            combined.extend(body)
    verify(combined, json.loads((HERE / "inputs.json").read_text())["files"][path])
    if args.fetch and not out.exists():
        with out.open("xb") as f:
            f.write(combined)
    if out.read_bytes() != combined:
        raise ValueError("Different monthly concatenation")
    print(
        "Verified January 2021 through December 2025 and the joined file", len(combined)
    )


if __name__ == "__main__":
    main()
