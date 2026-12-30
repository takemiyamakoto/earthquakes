"""Prepare the solid CRUST1.0 layers and upper mantle, with standard Python.

    python3 scripts/loading_crust.py
    python3 scripts/loading_crust.py --verify  # offline

Laske, Masters, Ma and Pasyanos (2013), EGU2013-2658.
https://igppweb.ucsd.edu/~gabi/crust1.html
"""

import argparse
import json
import struct
import tarfile

if __package__:
    from . import loading_weather as weather
else:
    import loading_weather as weather


MANIFEST = weather.MANIFEST.with_name("crust.json")
ARCHIVE = "crust1.0.tar.gz"
CELLS = 180 * 360
LAYER = struct.Struct("<4H")


def profile(boundaries, vp, vs, rho):
    """Convert elevations to solid thickness. All inputs in hundredths."""
    out = bytearray()
    # Top of the first sediment layer is the bottom of ice. The last
    # boundary is the Moho elevation, with mantle properties below it.
    for i in range(2, 9):
        h = boundaries[i] - boundaries[i+1] if i < 8 else 0
        if h < 0:
            raise ValueError("Inverted CRUST1.0 interfaces")
        if h or i == 8:
            if not (rho[i] > 0 and vp[i] > vs[i] > 0 and 3 * vp[i]**2 > 4 * vs[i]**2):
                raise ValueError("Nonphysical elastic parameters in a solid layer")
        out.extend(LAYER.pack(h, vp[i], vs[i], rho[i]))
    return out


def values(row):
    # CRUST1.0 ASCII fields have exactly two digits after the decimal.
    fields = row.split()
    if len(fields) != 9 or any(f[-3:-2] != b"." for f in fields):
        raise ValueError("Unexpected CRUST1.0 precision or column count")
    return [int(f.replace(b".", b"")) for f in fields]


def derive(archive, out):
    with tarfile.open(archive, "r:gz") as tar:
        tables = [tar.extractfile(f"crust1.{name}").read().splitlines()
                  for name in ("bnds", "vp", "vs", "rho")]
    if any(len(t) != CELLS for t in tables):
        raise ValueError("Expected one CRUST1.0 row per 1-degree cell")
    with out.open("wb") as stream:
        for rows in zip(*tables, strict=True):
            stream.write(profile(*map(values, rows)))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--verify", action="store_true", help="check the archive and derived grid offline")
    args = parser.parse_args()
    book = json.loads(MANIFEST.read_text(encoding="utf-8"))
    source = book["inputs"][ARCHIVE]
    archive = weather.CACHE / "crust" / ARCHIVE
    out = weather.CACHE / "crust.bin"
    expected = book["outputs"][out.name]
    try:
        if not args.verify and not archive.exists():
            archive.parent.mkdir(parents=True, exist_ok=True)
            weather.fetch(archive, source)
        weather.check_file(archive, source)
        if args.verify:
            weather.check_file(out, expected)
        else:
            part = out.with_suffix(".part")
            try:
                derive(archive, part)
                weather.check_file(part, expected)
                part.replace(out)
            finally:
                part.unlink(missing_ok=True)
    except (OSError, ValueError) as exc:
        parser.error(str(exc).replace(weather.MANIFEST.name, MANIFEST.name))
    print(f"Verified CRUST1.0 archive and {CELLS:,} solid profiles.")


if __name__ == "__main__":
    main()
