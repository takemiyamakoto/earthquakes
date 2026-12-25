"""Fetch daily records of the Sun, the solar wind, the magnetic field and the
Earth's rotation, and derive the table read by research/sky.

    python3 scripts/sky.py             # fetch what is missing, check digests, derive
    python3 scripts/sky.py --refresh   # download again, record new digests, derive

Kept apart from scripts/sources.py, which a frozen 2027 test records by digest.
The providers extend and revise these files daily, so a new download will not
match the digests in data/sources.json until --refresh records it.

data/sky.csv holds the columns that anyone may redistribute. The sunspot number
and Dst are limited to noncommercial use, so the table that also has those two
goes to the ignored .cache/sources/sky/sky.csv. Nothing is filled in or smoothed.
"""

import json
import sys
from datetime import date, timedelta

try:
    from scripts.derive import write_csv
    from scripts.sources import CACHE, LEDGER, ROOT, fetch, ledger
except ImportError:
    from derive import write_csv
    from sources import CACHE, LEDGER, ROOT, fetch, ledger

START = date(1932, 1, 1)
COLUMNS = ("date", "sunspots", "f107", "ap", "kp_max", "kp_sum", "dst", "wind_speed", "proton_density",
           "pressure", "imf", "lod", "pole_x", "pole_y", "wind_hours", "imf_hours")
#: Columns whose providers do not allow commercial use.
RESTRICTED = ("sunspots", "dst")
OPEN = tuple(c for c in COLUMNS if c not in RESTRICTED)
OUT, FULL = ROOT / "data" / "sky.csv", CACHE / "sky" / "sky.csv"

SOURCES = {
    "gfz_kp": (
        [("kp.txt", "https://kp.gfz.de/app/files/Kp_ap_Ap_SN_F107_since_1932.txt")],
        {"title": "Kp, ap and Ap indices, sunspot number and 10.7 cm radio flux, daily since 1932",
         "license": "CC BY 4.0, except the sunspot number, which is CC BY-NC 4.0 and is not redistributed",
         "citation": "Matzka et al. (2021), doi:10.1029/2020SW002641 and doi:10.5880/Kp.0001. "
                     "Radio flux from Natural Resources Canada, Tapping (2013), doi:10.1002/swe.20064. "
                     "Sunspot number from WDC-SILSO, Royal Observatory of Belgium, Brussels",
         "use": "Test of solar and geomagnetic signals in the forecast, exploratory"}),
    "omni2": (
        [("omni_01_av.dat", "https://spdf.gsfc.nasa.gov/pub/data/omni/low_res_omni/omni_01_av.dat")],
        {"title": "OMNI2 near-Earth solar wind, magnetic field and indices, daily averages since 1963",
         "license": "CC0, except Dst, whose provider does not allow commercial use and which is not redistributed",
         "citation": "Papitashvili and King (2020), doi:10.48322/5fmx-hv56. "
                     "Dst from WDC for Geomagnetism, Kyoto, doi:10.17593/14515-74000",
         "use": "Test of solar wind signals in the forecast, exploratory"}),
    "iers_finals": (
        [("finals.all.iau2000.txt", "https://datacenter.iers.org/data/latestVersion/finals.all.iau2000.txt")],
        {"title": "Earth orientation parameters, finals.all (IAU2000), Bulletin A, daily since 1973",
         "license": "U.S. public domain",
         "citation": "IERS Rapid Service/Prediction Center, U.S. Naval Observatory",
         "use": "Test of Earth rotation signals in the forecast, exploratory. Predicted days are dropped."}),
    "igrf": (
        [("igrf14coeffs.txt", "https://www.ngdc.noaa.gov/IAGA/vmod/coeffs/igrf14coeffs.txt")],
        {"title": "International Geomagnetic Reference Field, 14th generation, every five years since 1900",
         "license": "CC BY 4.0",
         "citation": "International Association of Geomagnetism and Aeronomy, IGRF-14, doi:10.5281/zenodo.14012302. "
                     "File from NOAA National Centers for Environmental Information",
         "use": "Test of the Earth's own magnetic field in the forecast, exploratory"}),
}


def value(text, fill):
    """The source's own digits, or nothing where it holds its fill value."""
    return "" if float(text) == fill else text.rstrip(".")


def thirds(texts):
    """Largest and sum of the day's Kp values, counted in whole thirds so that
    rounding in the file (5.333) does not add up."""
    counts = []
    for text in texts:
        if float(text) == -1:
            return "", ""
        count = round(float(text) * 3)
        if not 0 <= count <= 27 or abs(float(text) * 3 - count) > 0.002:
            raise ValueError(f"{text} is not a Kp value")
        counts.append(count)
    return f"{max(counts) / 3:.3f}", f"{sum(counts) / 3:.3f}"


def gfz(lines):
    """Layout from the file's own header."""
    out = {}
    for line in lines:
        if line.startswith("#"):
            continue
        p = line.split()
        if len(p) != 28:
            raise ValueError(f"Expected 28 fields: {line!r}")
        top, total = thirds(p[7:15])
        out[date(*map(int, p[:3]))] = {"sunspots": value(p[24], -1), "f107": value(p[26], -1),
                                       "ap": value(p[23], -1), "kp_max": top, "kp_sum": total}
    return out


#: Word number and fill value, from omni2.text beside the data. `imf` is word 9,
#: the average field magnitude. The hour counts are zero where nothing was measured.
OMNI = {"dst": (41, 99999), "wind_speed": (25, 9999), "proton_density": (24, 999.9), "pressure": (29, 99.99),
        "imf": (9, 999.9), "wind_hours": (8, 0), "imf_hours": (7, 0)}


def omni(lines):
    out = {}
    for line in lines:
        p = line.split()
        if len(p) != 55:
            raise ValueError(f"Expected 55 words: {line!r}")
        day = date(int(p[0]), 1, 1) + timedelta(days=int(p[1]) - 1)
        out[day] = {name: value(p[word - 1], fill) for name, (word, fill) in OMNI.items()}
    return out


#: Modified Julian Date zero, and the first day of the file. Its length of day
#: is a placeholder of zero, because no earlier day was there to compare with.
MJD0, FIRST = date(1858, 11, 17), date(1973, 1, 2)


def finals(lines):
    """Layout from readme.finals2000A. Bulletin A only, already in milliseconds
    and arcseconds. "I" marks observed values and "P" predictions."""
    out = {}
    for line in lines:
        line = line.rstrip("\n").ljust(96)
        day = MJD0 + timedelta(days=int(float(line[7:15])))
        if (day.year % 100, day.month, day.day) != tuple(int(line[i:i + 2]) for i in (0, 2, 4)):
            raise ValueError(f"Date and Julian date disagree: {line!r}")
        row = {}
        if line[16] == "I":
            row.update(pole_x=line[18:27].strip(), pole_y=line[37:46].strip())
        if line[57] == "I" and day != FIRST:
            row["lod"] = line[79:86].strip()
        out[day] = row
    return out


def merge(*records):
    """One row per day from START to the last day on which any record has a value."""
    last = max(day for record in records for day, row in record.items() if any(row.values()))
    rows = []
    for i in range((last - START).days + 1):
        day = START + timedelta(days=i)
        found = {k: v for record in records for k, v in record.get(day, {}).items()}
        rows.append([day.isoformat(), *(found.get(c, "") for c in COLUMNS[1:])])
    return rows


def derive():
    def lines(name):
        return (CACHE / name / SOURCES[name][0][0][0]).read_text("ascii").splitlines()

    rows = merge(gfz(lines("gfz_kp")), omni(lines("omni2")), finals(lines("iers_finals")))
    keep = [COLUMNS.index(c) for c in OPEN]
    write_csv(OUT, OPEN, [[r[i] for i in keep] for r in rows])
    write_csv(FULL, COLUMNS, rows)
    for i, name in enumerate(COLUMNS[1:], 1):
        held = [r[0] for r in rows if r[i]]
        empty = sum(not r[i] for r in rows if r[0] >= "1992")
        print(f"  {name:15} {held[0]} to {held[-1]}, {empty:,} empty since 1992")


if __name__ == "__main__":
    book = ledger()
    for name, spec in SOURCES.items():
        if "--refresh" in sys.argv:
            book.pop(name, None)
            for file, _ in spec[0]:
                (CACHE / name / file).unlink(missing_ok=True)
        fetch(name, spec, book, False)
    # Read the ledger again, in case another script wrote to it meanwhile.
    book = {**ledger(), **{name: book[name] for name in SOURCES}}
    LEDGER.write_text(json.dumps(dict(sorted(book.items())), indent=1) + "\n", "utf-8")
    derive()
