"""Offline historical probability of one or more reported M5+ events within 150 km."""

import argparse
import bisect
import csv
from datetime import date, timedelta
import json
import struct
import subprocess
import sys
import zipfile

sys.dont_write_bytecode = True
import historical as archive  # noqa: E402

START = date(2014, 1, 1)
LAST = date(2026, 12, 21)
MODES = ("revised", "delayed")
DISPLAY = {
    "makoto": "Local Makoto",
    "ridge": "Local ridge",
    "cart": "Local CART",
    "stateProduct": "State product",
    "oldProduct": "Two-part product",
    "soon": "Soon calibrated",
    "statePoisson": "State Poisson",
    "soonPoisson": "Soon Poisson",
}
NOTES = (
    "Exploratory historical replay. These probabilities do not establish hazard or the time of a future earthquake.",
    "The delay simulation changes added forecast corrections. Both scenarios use revised upstream grids.",
    "Forecasts include cell centers inside the circle. Recorded events use exact epicenters.",
    "Calibration uses earlier worldwide queries. It need not describe this location. No horizon passed every reliability test.",
)


def resolve(lat, lon, days, requested, previous):
    if not (-90 <= lat <= 90 and -180 <= lon <= 180):
        raise ValueError(
            "Latitude must be in [−90, 90] and longitude in [−180, 180] degrees"
        )
    if days not in (1, 7, 30):
        raise ValueError("Choose 1, 7 or 30 days")
    try:
        when = date.fromisoformat(requested)
    except ValueError:
        raise ValueError("Expected a valid calendar date YYYY-MM-DD") from None
    if str(when) != requested or not START <= when <= LAST:
        raise ValueError(f"Use YYYY-MM-DD between {START} and {LAST} inclusive")
    anchor = date(when.year - when.year % 2, 1, 1)
    exclusive = min(date(anchor.year + 2, 1, 1), LAST + timedelta(days=1))
    idx = min((when - anchor).days // days, (exclusive - anchor).days // days - 1)
    issue = anchor + timedelta(days=idx * days)
    if when != issue and not previous:
        raise ValueError(
            f"No complete {days}-day issue on {when}. Use --issue {issue} or explicitly choose --previous"
        )
    return issue


def observed(lat, lon, issue, end):
    count = 0
    for name in ("history", "catalog", "confirm-2026"):
        with (archive.ROOT / f"data/{name}.csv").open() as f:
            for row in csv.DictReader(f):
                if str(issue) <= row["time"][:10] < str(end) and float(row["mag"]) >= 5:
                    count += archive.inside(
                        lat, lon, float(row["latitude"]), float(row["longitude"])
                    )
    return count


def context(issue, days, values):
    period = "replay" if issue.year == 2026 else "dev"
    table = archive.read(archive.LOCAL, period + ".json")
    cuts = table["probabilityCuts"]
    result = {
        "period": "2014–25" if period == "replay" else "2012–13",
        "population": "8,192 fixed worldwide query points, local Makoto only",
    }
    for mode in MODES:
        data = table["days"][str(days)]["global"][mode]["methods"]["makoto"]
        j = bisect.bisect_right(cuts, values[mode]["makoto"])
        size, expected, hits = data["bands"][j]
        result[mode] = dict(
            lower=([0] + cuts)[j],
            upper=(cuts + [1])[j],
            queries=int(size),
            occupied=int(hits),
            meanForecast=expected / size if size else None,
            frequency=hits / size if size else None,
        )
    return result


def query(lat, lon, days, requested, previous=False, include_observed=False):
    issue = resolve(lat, lon, days, requested, previous)
    end = issue + timedelta(days=days)
    cells, values = archive.probabilities(lat, lon, issue, days)
    result = dict(
        lat=lat,
        lon=lon,
        radiusKm=150,
        magnitudeAtLeast=5,
        days=days,
        requested=requested,
        issue=str(issue),
        usedPrevious=str(issue) != requested,
        endExclusive=str(end),
        timeZone="UTC",
        gridCells=cells,
        probabilities=values,
        calibration=context(issue, days, values),
        notes=NOTES,
    )
    if include_observed:
        result["observed"] = dict(count=observed(lat, lon, issue, end))
    return result


def percent(v):
    if v is None:
        return "no data"
    if 0 < v < 0.0001:
        return f"{v * 100:.3g}%"
    if 0.9999 < v < 1:
        return ">99.99%"
    return f"{v:.2%}"


def describe(r):
    print(
        f"Historical M5+ replay within 150 km of ({r['lat']}, {r['lon']}) · {r['gridCells']} grid centers"
    )
    if r["usedPrevious"]:
        print(f"Requested {r['requested']}. Using the preceding complete issue.")
    print(
        f"{r['days']} days from {r['issue']} 00:00 to {r['endExclusive']} 00:00 UTC (end excluded)"
    )
    print("\nChance of at least one reported earthquake")
    print(f"{'Forecast':<22}{'Revised':>12}{'Delayed':>12}")
    for k, label in DISPLAY.items():
        print(
            f"{label:<22}"
            + "".join(f"{percent(r['probabilities'][s][k]):>12}" for s in MODES)
        )
    ref = r["calibration"]
    print(f"\nLocal Makoto calibration across worldwide queries in {ref['period']}")
    for mode in MODES:
        x = ref[mode]
        band = f"[{x['lower']:.1%}, {x['upper']:.1%}" + (
            "]" if x["upper"] == 1 else ")"
        )
        print(
            f"{mode.title():<9}{band}  mean {percent(x['meanForecast'])}, recorded {percent(x['frequency'])} ({x['occupied']:,}/{x['queries']:,})"
        )
    if "observed" in r:
        print(
            f"\nCatalog count in the selected circle and interval — {r['observed']['count']}"
        )
    print()
    for line in NOTES:
        print(line)


def main():
    p = argparse.ArgumentParser(description=__doc__, allow_abbrev=False)
    p.add_argument(
        "--lat", type=float, required=True, help="Latitude in degrees north, −90 to 90"
    )
    p.add_argument(
        "--lon",
        type=float,
        required=True,
        help="Longitude in degrees east, −180 to 180",
    )
    p.add_argument("--days", type=int, required=True, choices=(1, 7, 30))
    p.add_argument(
        "--issue",
        required=True,
        help=f"Exact UTC issue YYYY-MM-DD, {START} through {LAST}",
    )
    p.add_argument(
        "--previous",
        action="store_true",
        help="Permit the latest complete archived issue on or before the date",
    )
    p.add_argument(
        "--observed",
        action="store_true",
        help="Also report the catalog count for the selected interval",
    )
    p.add_argument(
        "--json", action="store_true", help="Print JSON with probability fractions"
    )
    args = p.parse_args()
    try:
        result = query(
            args.lat, args.lon, args.days, args.issue, args.previous, args.observed
        )
    except FileNotFoundError as exc:
        if exc.filename == "zstd":
            p.error(
                "Missing zstd executable. This replay uses local compressed forecast archives."
            )
        p.error(
            f"Missing local input {exc.filename}. See the point replay README for prerequisites."
        )
    except (
        ValueError,
        OSError,
        struct.error,
        KeyError,
        IndexError,
        subprocess.CalledProcessError,
        zipfile.BadZipFile,
    ) as exc:
        p.error(str(exc))
    if args.json:
        print(json.dumps(result, allow_nan=False, ensure_ascii=False))
    else:
        describe(result)


if __name__ == "__main__":
    main()
