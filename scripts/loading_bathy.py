"""Prepare unquantized ETOPO 2022 heights at five arcminute spacing.

    python3 scripts/loading_bathy.py
    python3 scripts/loading_bathy.py --verify  # offline, standard library

The NOAA NCEI source pin matches scripts/terrain.mjs. Only its raw NOAA
response enters this calculation. No display raster is read or modified.
"""

import argparse
import json
import math
import struct

if __package__:
    from . import loading_weather as weather
else:
    import loading_weather as weather


MANIFEST = weather.MANIFEST.with_name("bathy.json")
INPUT = "ETOPO_2022_v1_60s.dods"
ROWS, COLS = 2160, 4320


def decode(response, rows=ROWS, cols=COLS):
    """Check DAP2 grid registration, then retain the Float32 heights verbatim."""
    marker = b"Data:\n"
    end = response.find(marker)
    schema = f"Float32 z[latitude = {rows}][longitude = {cols}];".encode()
    if end < 0 or schema not in response[:end]:
        raise ValueError("Unexpected ETOPO schema")
    cursor = end + len(marker)

    def take(count, width):
        nonlocal cursor
        end = cursor + 8 + count * width
        if end > len(response) or struct.unpack_from(">II", response, cursor) != (count, count):
            raise ValueError("Unexpected ETOPO array size")
        data = memoryview(response)[cursor + 8:end]
        cursor = end
        return data

    heights = take(rows * cols, 4)
    for size, start in ((rows, -90), (cols, 0)):
        axis = take(size, 8)
        for i, (value,) in enumerate(struct.iter_unpack(">d", axis)):
            if not math.isclose(value, start + (i + .5) / 12, rel_tol=0, abs_tol=1e-9):
                raise ValueError("Unexpected ETOPO cell center or axis order")
    if cursor != len(response):
        raise ValueError("Trailing bytes in ETOPO response")
    return heights


def prepare(book, cache, verify):
    source = cache / "bathy" / INPUT
    out = cache / "bathy.bin"
    record = book["inputs"][INPUT]
    if not verify and not source.exists():
        source.parent.mkdir(parents=True, exist_ok=True)
        weather.fetch(source, record)
    weather.check_file(source, record)
    expected = book["outputs"][out.name]
    if verify:
        weather.check_file(out, expected)
    else:
        part = out.with_suffix(".part")
        try:
            part.write_bytes(decode(source.read_bytes()))
            weather.check_file(part, expected)
            part.replace(out)
        finally:
            part.unlink(missing_ok=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--verify", action="store_true", help="verify both cached files offline")
    args = parser.parse_args()
    try:
        prepare(json.loads(MANIFEST.read_text()), weather.CACHE, args.verify)
    except (OSError, ValueError) as exc:
        parser.error(str(exc).replace(weather.MANIFEST.name, MANIFEST.name))
    print("Verified the NOAA ETOPO 2022 grid and unquantized five-arcminute heights.")


if __name__ == "__main__":
    main()
