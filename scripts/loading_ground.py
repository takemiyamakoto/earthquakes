"""Annual 0–10 cm soil temperature wave from NCEP/NCAR Reanalysis 1.

Run scripts/loading_weather.py first to prepare the target land mask. Then

    .cache/loading/py/bin/python scripts/loading_ground.py
    python3 scripts/loading_ground.py --verify  # offline, standard library

Data provided by NOAA PSL, Boulder, Colorado, USA. The result describes the
2000–2013 seasonal cycle and uses the whole period, including later months.
"""

import argparse
import json
import math
from datetime import date
from importlib.util import find_spec

if __package__:
    from . import loading_weather as weather
else:
    import loading_weather as weather


MANIFEST = weather.MANIFEST.with_name("ground.json")
TEMP = "tmp.0-10cm.mon.mean.nc"
MASK = "land.sfc.gauss.nc"
MONTHS = [date(y, m, 1) for y in range(2000, 2014) for m in range(1, 13)] + [date(2014, 1, 1)]
OMEGA = math.tau / 365.2425


def design(start, end):
    """Exact average of [1, cos, -sin] over this calendar month."""
    a = OMEGA * (start - date(1970, 1, 1)).days
    width = OMEGA * (end - start).days
    return (1., (math.sin(a + width) - math.sin(a)) / width,
            (math.cos(a + width) - math.cos(a)) / width)


def harmonic(values):
    """Least squares for mean + real((a + ib) exp(i omega t)) at each land point."""
    import numpy as np

    months = list(zip(MONTHS, MONTHS[1:]))
    basis = np.array([design(a, b) for a, b in months])
    weights = np.sqrt([(b - a).days for a, b in months])[:, None]
    # Remove an arbitrary constant before fitting to keep constant series exact.
    anomaly = np.asarray(values, dtype=float) - values[0]
    fit = np.linalg.lstsq(basis * weights, anomaly * weights, rcond=None)[0]
    return fit[1] + 1j * fit[2]


def resample(lat, land, wave, target):
    """Cyclic bilinear interpolation, renormalized over native land cells."""
    import numpy as np

    y = np.interp(np.arange(73) * 2.5 - 90, -lat, np.arange(len(lat)))
    x = np.arange(144) * land.shape[1] / 144
    j, i = y.astype(int), x.astype(int)
    dy, dx = y - j, x - i
    total = np.zeros(target.shape)
    out = np.zeros(target.shape, dtype=complex)
    for row, wy in [(j, 1 - dy), (np.minimum(j + 1, len(lat) - 1), dy)]:
        for col, wx in [(i, 1 - dx), ((i + 1) % land.shape[1], dx)]:
            corners = (row[:, None], col)
            weight = np.outer(wy, wx) * land[corners]
            total += weight
            out += weight * wave[corners]

    if np.any(total[target] <= 0):
        raise ValueError("No native land support for a target land point")
    out[target] /= total[target]
    out[~target] = 0.
    # Nearest Gaussian latitude at either cap. Longitude is arbitrary at a pole.
    for row in (0, -1):
        mask = target[row]
        if mask.any():
            out[row, mask] = out[row, mask].mean()
    return out.astype("<c8")


def derive():
    import netCDF4
    import numpy as np

    with netCDF4.Dataset(weather.RAW / TEMP) as d, netCDF4.Dataset(weather.RAW / MASK) as m:
        field = d["tmp"]
        lat = np.asarray(d["lat"][:], dtype=float)
        if (field.dimensions != ("time", "lat", "lon") or field.units != "degK"
                or field.level_desc != "Between 0-10 cm BGL" or field.statistic != "Mean"
                or d["time"].units != "hours since 1800-01-01 00:00:0.0"
                or d["time"].avg_period != "0000-01-00 00:00:00"):
            raise ValueError("Unexpected units, level or averaging interval")
        if (len(lat) != 94 or not np.all(np.diff(lat) < 0)
                or not np.array_equal(d["lon"][:], 1.875 * np.arange(192))
                or not np.array_equal(lat, m["lat"][:])
                or not np.array_equal(d["lon"][:], m["lon"][:])):
            raise ValueError("Unexpected Gaussian grid")
        hours = np.array([24 * (day - date(1800, 1, 1)).days for day in MONTHS])
        times = d["time"][:]
        first, stop = np.searchsorted(times, [hours[0], hours[-1]])
        if not np.array_equal(times[first:stop], hours[:-1]):
            raise ValueError("Expected all 168 monthly means in 2000–2013")

        mask = m["land"][0]
        if np.ma.is_masked(mask) or not np.isin(mask, (0, 1)).all():
            raise ValueError("Invalid native land mask")
        land = np.asarray(mask, dtype=bool)
        samples = field[first:stop][:, land]
        if np.ma.is_masked(samples) or not np.isfinite(samples).all():
            raise ValueError("Missing land temperature")
        wave = np.zeros(land.shape, dtype=complex)
        wave[land] = harmonic(np.asarray(samples))

    target = np.fromfile(weather.CACHE / "land.bin", dtype="<f4").reshape(73, 144)
    return resample(lat, land, wave, target.astype(bool))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--verify", action="store_true", help="verify cached bytes only")
    args = parser.parse_args()
    book = json.loads(MANIFEST.read_text(encoding="utf-8"))
    out = weather.CACHE / "ground.bin"
    expected = book["outputs"][out.name]
    if not args.verify and not all(find_spec(p) for p in ("numpy", "netCDF4")):
        parser.error("Use the Python environment for scripts/loading_weather.py")
    land = weather.CACHE / "land.bin"
    if not land.exists():
        parser.error("Run scripts/loading_weather.py first")
    try:
        weather.check_file(land, book["land_mask"])
        for name, record in book["inputs"].items():
            path = weather.RAW / name
            if not args.verify and not path.exists():
                weather.RAW.mkdir(parents=True, exist_ok=True)
                weather.fetch(path, record)
            weather.check_file(path, record)
        if args.verify:
            weather.check_file(out, expected)
        else:
            part = out.with_suffix(".part")
            try:
                derive().tofile(part)
                weather.check_file(part, expected)
                part.replace(out)
            finally:
                part.unlink(missing_ok=True)
    except ValueError as exc:
        parser.error(str(exc).replace(weather.MANIFEST.name, MANIFEST.name))
    print("Verified the two source grids, land mask and annual ground temperature harmonic.")


if __name__ == "__main__":
    main()
