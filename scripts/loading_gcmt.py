"""Join the 60 Standard Global CMT monthly files for 2021–2025.

    python3 scripts/loading_gcmt.py
    python3 scripts/loading_gcmt.py --verify  # offline

Uses only the Python standard library. The earlier catalog remains pinned
in data/sources.json. This script only prepares its separate continuation.
"""

import argparse
import json
from pathlib import Path

if __package__:
    from . import loading_weather as weather
else:
    import loading_weather as weather


MANIFEST = weather.MANIFEST.with_name("gcmt.json")
CACHE = weather.CACHE
BASE = "https://www.ldeo.columbia.edu/~gcmt/projects/CMT/catalog/NEW_MONTHLY"
MONTHS = "jan feb mar apr may jun jul aug sep oct nov dec".split()
FILES = {f"{month}{year % 100:02}.ndk": (year, number)
         for year in range(2021, 2026)
         for number, month in enumerate(MONTHS, start=1)}


def validate_month(data, year, month, seen):
    """Check the five fixed-width lines and standard processing status."""
    lines = data.splitlines()
    if (not data or not data.isascii() or not data.endswith(b"\n")
            or len(lines) % 5 or any(len(line) != 80 for line in lines)):
        raise ValueError(f"Malformed NDK in {year}-{month:02}")
    prefix = f"{year}/{month:02}/".encode("ascii")
    for i in range(0, len(lines), 5):
        origin, source, centroid = lines[i:i + 3]
        if origin[5:13] != prefix:
            raise ValueError(f"Wrong reference month in {year}-{month:02}")
        if not centroid.startswith(b"CENTROID:") or centroid[64:66] != b"S-":
            raise ValueError(f"Expected Standard CMT in {year}-{month:02}")
        event = source[:16].strip()
        if not event or event in seen:
            raise ValueError(f"Missing or duplicate event name in {year}-{month:02}")
        seen.add(event)


def prepare(book, cache: Path, verify):
    inputs = book["inputs"]
    if inputs.keys() != FILES.keys() or any(
        inputs[name]["url"] != f"{BASE}/{year}/{name}" for name, (year, _) in FILES.items()
    ):
        raise ValueError("Expected only the standard January 2021–December 2025 files")
    raw = cache / "gcmt"
    if not verify:
        raw.mkdir(parents=True, exist_ok=True)
    seen = set()
    combined = bytearray()
    for name, (year, month) in FILES.items():
        path = raw / name
        if not verify and not path.exists():
            weather.fetch(path, inputs[name])
        weather.check_file(path, inputs[name])
        data = path.read_bytes()
        validate_month(data, year, month, seen)
        combined.extend(data)

    out = cache / "later.ndk"
    expected = book["outputs"][out.name]
    if len(seen) != expected["records"]:
        raise ValueError("Unexpected number of Global CMT solutions")
    if verify:
        weather.check_file(out, expected)
        if out.read_bytes() != combined:
            raise ValueError("later.ndk differs from the chronological concatenation")
    else:
        part = out.with_suffix(".part")
        try:
            part.write_bytes(combined)
            weather.check_file(part, expected)
            part.replace(out)
        finally:
            part.unlink(missing_ok=True)
    return len(seen)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--verify", action="store_true", help="check the local archive offline")
    args = parser.parse_args()
    book = json.loads(MANIFEST.read_text(encoding="utf-8"))
    try:
        count = prepare(book, CACHE, args.verify)
    except (OSError, ValueError) as exc:
        parser.error(str(exc).replace(weather.MANIFEST.name, MANIFEST.name))
    print(f"Verified {len(FILES)} monthly files and {count:,} Standard Global CMT records.")


if __name__ == "__main__":
    main()
