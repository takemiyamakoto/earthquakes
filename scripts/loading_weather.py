"""Prepare daily NCEP/NCAR Reanalysis 1 fields for research/loading.

    python3.12 -m venv .cache/loading/py
    .cache/loading/py/bin/python -m pip install numpy==2.2.6 netCDF4==1.7.2 cftime==1.6.4.post1
    .cache/loading/py/bin/python scripts/loading_weather.py
    python3 scripts/loading_weather.py --verify   # offline, standard library only

NOAA Physical Sciences Laboratory, Boulder, Colorado, USA, supplied the
data. See research/loading/weather.json for sources and the binary format.
Only missing inputs are fetched. A changed source or output stops the run.
"""

import argparse
import hashlib
import json
import time
from datetime import date
from importlib.util import find_spec
from pathlib import Path
from urllib.request import urlopen

ROOT = Path(__file__).resolve().parents[1]
CACHE = ROOT / ".cache" / "loading"
RAW = CACHE / "ncep"
MANIFEST = ROOT / "research" / "loading" / "weather.json"
YEARS = range(1999, 2014)


def check_file(path, record):
    digest = hashlib.sha256()
    with path.open("rb") as stream:
        for block in iter(lambda: stream.read(1024 * 1024), b""):
            digest.update(block)
    if path.stat().st_size != record["bytes"] or digest.hexdigest() != record["sha256"]:
        raise ValueError(f"{path} differs from {MANIFEST.name}")


def fetch(path, record):
    part = path.with_suffix(".part")
    try:
        for attempt in range(4):
            try:
                with urlopen(record["url"], timeout=90) as response:
                    body = response.read(record["bytes"] + 1)
                break
            except OSError:
                if attempt == 3:
                    raise
                time.sleep(2 ** attempt)
        part.write_bytes(body)
        check_file(part, record)
        part.replace(path)
    finally:
        part.unlink(missing_ok=True)


def read_grid(path, variable, level, unit, year):
    import netCDF4
    import numpy as np

    with netCDF4.Dataset(path) as data:
        field = data[variable]
        if field.level_desc != level or field.units.strip() != unit:
            raise ValueError(f"{path} has an unexpected level or unit")
        if (field.dimensions != ("time", "lat", "lon")
                or not np.array_equal(data["lat"][:], 90 - 2.5 * np.arange(73))
                or not np.array_equal(data["lon"][:], 2.5 * np.arange(144))):
            raise ValueError(f"{path} has an unexpected grid")

        if year is not None:
            # The dates mark the start of each UTC day, including leap days.
            start = date(year, 1, 1)
            days = (date(year + 1, 1, 1) - start).days
            hours = 24 * ((start - date(1800, 1, 1)).days + np.arange(days))
            if (data["time"].units != "hours since 1800-01-01 00:00:0.0"
                    or field.statistic != "Mean"
                    or not np.array_equal(data["time"][:], hours)
                    or not np.array_equal(data["time_bnds"][:], np.column_stack((hours, hours + 24)))):
                raise ValueError(f"{path} does not cover each day of {year} exactly once")

        values = field[:]
        if np.ma.is_masked(values) or not np.all(np.isfinite(values)):
            raise ValueError(f"{path} has missing or invalid values")
        if year is None and (values.shape[0] != 1 or not np.all(np.isin(values, (0, 1)))):
            raise ValueError(f"{path} is not a binary land mask")
        return np.asarray(values, dtype="<f4")


def derive(records):
    for name, prefix, level, unit in (
        ("land.bin", "land", "Surface", ""),
        ("pressure.bin", "pres.sfc", "Surface", "Pascals"),
        ("temperature.bin", "air.sig995", "0.995 sigma", "degK"),
    ):
        out = CACHE / name
        part = out.with_suffix(".part")
        try:
            with part.open("wb") as stream:
                for year in ([None] if prefix == "land" else YEARS):
                    path = RAW / ("land.nc" if year is None else f"{prefix}.{year}.nc")
                    grid = read_grid(path, prefix.split(".")[0], level, unit, year)
                    grid.tofile(stream)
            check_file(part, records[name])
            part.replace(out)
        finally:
            part.unlink(missing_ok=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--verify", action="store_true", help="check cached inputs and outputs offline")
    args = parser.parse_args()
    book = json.loads(MANIFEST.read_text(encoding="utf-8"))
    if not args.verify:
        if not all(find_spec(module) for module in ("numpy", "netCDF4")):
            parser.error("Install NumPy and netCDF4 as shown at the top of scripts/loading_weather.py")
        RAW.mkdir(parents=True, exist_ok=True)
    for name, record in book["inputs"].items():
        path = RAW / name
        if not args.verify and not path.exists():
            print(f"Fetching {name}", flush=True)
            fetch(path, record)
        check_file(path, record)
    if args.verify:
        for name, record in book["outputs"].items():
            check_file(CACHE / name, record)
    else:
        derive(book["outputs"])
    print(f"Verified {len(book['inputs'])} NetCDF files and {len(book['outputs'])} grids.")


if __name__ == "__main__":
    main()
