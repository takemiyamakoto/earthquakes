"""Prepare four GOT5.5 ocean-height harmonics for the fault-loading study.

    .cache/loading/py/bin/python scripts/loading_ocean.py
    python3 scripts/loading_ocean.py --verify  # offline with the standard library

Uses the NumPy and netCDF4 environment in scripts/loading_weather.py. R. D.
Ray, NASA Goddard Space Flight Center. For research only. Never use these
data for navigation or applications that risk life or property.
"""

import argparse
import hashlib
import json
import tarfile
import time
from importlib.util import find_spec
from pathlib import Path
from urllib.request import urlopen

ROOT = Path(__file__).resolve().parents[1]
CACHE = ROOT / ".cache" / "loading"
MANIFEST = ROOT / "research" / "loading" / "ocean.json"
ARCHIVE = "GOT5.5.tar.gz"
WAVES = ("M2", "S2", "K1", "O1")
ROWS, COLS = 1441, 2880


def verify(path, record):
    with path.open("rb") as stream:
        digest = hashlib.sha256()
        for chunk in iter(lambda: stream.read(1 << 20), b""):
            digest.update(chunk)
    if path.stat().st_size != record["bytes"] or digest.hexdigest() != record["sha256"]:
        raise ValueError(f"{path} differs from {MANIFEST.name}")


def fetch(path, record):
    part = path.with_suffix(".part")
    try:
        for attempt in range(3):
            try:
                with urlopen(record["url"], timeout=120) as source, part.open("wb") as out:
                    while chunk := source.read(1 << 20):
                        out.write(chunk)
                        if out.tell() > record["bytes"]:
                            raise ValueError(f"{path} exceeds recorded length")
                break
            except OSError:
                if attempt == 2:
                    raise
                time.sleep(2 ** attempt)
        verify(part, record)
        part.replace(path)
    finally:
        part.unlink(missing_ok=True)


def coefficients(height, lag, wet):
    """cm and Greenwich lag in degrees to metres times exp(−i lag)."""
    import numpy as np

    radius = height[wet].astype(np.float64) / 100
    angle = np.deg2rad(lag[wet].astype(np.float64))
    if (not np.isfinite(radius).all() or not np.isfinite(angle).all()
            or np.any(radius < 0) or np.any((angle < 0) | (angle > 2 * np.pi))):
        raise ValueError("Invalid tidal height or phase")
    result = np.full((*wet.shape, 2), np.nan, dtype="<f4")
    # Round far below the 0.001 cm precision of GOT5.5 before casting.
    # This keeps the digest independent of tiny differences in trig libraries.
    result[wet, 0] = np.round(radius * np.cos(angle), 8) + 0.0
    result[wet, 1] = np.round(-radius * np.sin(angle), 8) + 0.0
    return result


def decode(data, wave):
    import netCDF4
    import numpy as np

    with netCDF4.Dataset("tidal.nc", memory=data) as grid:
        h, p = grid["amplitude"], grid["phase"]
        if (grid.Title != "GOT5.5 ocean tidal elevations" or grid.Constituent != wave
                or h.units != "cm" or p.units != "degrees" or p.long_name != "Phase lag"
                or h.dimensions != ("lat", "lon") or p.dimensions != h.dimensions
                or not np.array_equal(grid["latitude"][:], np.arange(ROWS) / 8 - 90)
                or not np.array_equal(grid["longitude"][:], np.arange(COLS) / 8)):
            raise ValueError(f"Unexpected GOT5.5 metadata for {wave}")
        # GOT latitude runs from south to north. Use the study's north-first order.
        height, phase = h[:][::-1], p[:][::-1]
    wet = ~np.ma.getmaskarray(height)
    if not np.array_equal(wet, ~np.ma.getmaskarray(phase)) or wet.all() or not wet.any():
        raise ValueError(f"Invalid ocean mask for {wave}")
    return wet, coefficients(height.data, phase.data, wet)


def derive(archive, out):
    import numpy as np

    # Only ocean height above the moving seafloor contributes water mass.
    # The archive also holds crustal displacement and extrapolations over land.
    members = {f"GOT5.5/ocean_tides/{wave.lower()}.nc": i for i, wave in enumerate(WAVES)}
    values = np.empty((ROWS, COLS, len(WAVES), 2), dtype="<f4")
    mask = None
    with tarfile.open(archive, "r:gz") as tar:
        for entry in tar:
            name = entry.name.removeprefix("./")
            if name not in members:
                continue
            if not entry.isfile():
                raise ValueError(f"Unexpected archive entry {name}")
            i = members.pop(name)
            with tar.extractfile(entry) as stream:
                wet, data = decode(stream.read(), WAVES[i])
            if mask is not None and not np.array_equal(mask, wet):
                raise ValueError(f"Ocean mask differs for {WAVES[i]}")
            mask = wet
            values[:, :, i, :] = data
            if not members:
                break
    if members:
        raise ValueError(f"Missing GOT5.5 grids: {sorted(members)}")
    values.tofile(out)


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--verify", action="store_true", help="verify the cached archive and grid offline")
    args = parser.parse_args()
    book = json.loads(MANIFEST.read_text(encoding="utf-8"))
    archive, out = CACHE / "ocean" / ARCHIVE, CACHE / "ocean.bin"
    source, output = book["inputs"][ARCHIVE], book["outputs"][out.name]
    if not args.verify:
        if not all(find_spec(module) for module in ("numpy", "netCDF4")):
            parser.error("Install NumPy and netCDF4 as shown in scripts/loading_weather.py")
        archive.parent.mkdir(parents=True, exist_ok=True)
        if not archive.exists():
            print(f"Fetching {ARCHIVE}", flush=True)
            fetch(archive, source)
    verify(archive, source)
    if args.verify:
        verify(out, output)
    else:
        part = out.with_suffix(".part")
        try:
            derive(archive, part)
            verify(part, output)
            part.replace(out)
        finally:
            part.unlink(missing_ok=True)
    print(f"Verified {ARCHIVE} and {out.name} ({', '.join(WAVES)}).")


if __name__ == "__main__":
    main()
