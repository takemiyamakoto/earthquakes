"""Turn NGL IGS20 daily positions into annual horizontal baseline rates.

The station inventory and indicators of equipment changes are pinned in
gps.json. NGL appends new solutions and sometimes reprocesses old ones.
Accept appended days, but never silently replace the historical series.
Run with --verify for offline verification of local inputs and products.
"""
import argparse
import hashlib
import itertools
import json
import math
from datetime import date, timedelta
from pathlib import Path
from urllib.request import urlopen

ROOT = Path(__file__).resolve().parents[1]
STUDY = ROOT / "research" / "loading"
CACHE = ROOT / ".cache" / "loading" / "geodesy" / "gps"
MANIFEST = STUDY / "gps.json"
MJD = date(1858, 11, 17)
START = (date(1986, 1, 1) - MJD).days
END = (date(2026, 1, 1) - MJD).days
RADIUS = 6371.
LAG = 365
MIN_PAIRS = 90


def distance(a, b):
    la, lo = map(math.radians, a)
    lb, lp = map(math.radians, b)
    h = math.sin((la-lb)/2)**2 + math.cos(la)*math.cos(lb)*math.sin((lo-lp)/2)**2
    return 2*RADIUS*math.asin(math.sqrt(min(1., h)))


def tangent(a, b):
    """Unit vector pointing from a toward b in the local east/north basis."""
    lat, lon = map(math.radians, a)
    phi, lam = map(math.radians, b)
    east = math.cos(phi)*math.sin(lam-lon)
    north = math.cos(lat)*math.sin(phi) - math.sin(lat)*math.cos(phi)*math.cos(lam-lon)
    length = math.hypot(east, north)
    if length < 1e-10:
        raise ValueError("baseline has no unique direction")
    return east/length, north/length


def historical(content):
    """Keep the exact header and every historical day, ignoring later appends."""
    lines = content.splitlines(keepends=True)
    if not lines or lines[0].split()[:4] != [b"site", b"YYMMMDD", b"yyyy.yyyy", b"__MJD"]:
        raise ValueError("unexpected tenv3 header")
    return lines[0] + b"".join(line for line in lines[1:] if int(line.split()[3]) < END)


def load(code, record, base, verify):
    path = CACHE / (code + ".tenv3")
    if path.exists() or verify:
        content = path.read_bytes()
    else:
        with urlopen(base + path.name, timeout=90) as response:
            content = response.read()
    data = historical(content)
    if hashlib.sha256(data).hexdigest() != record["historical_sha256"]:
        raise ValueError(f"NGL historical data changed for {code}. Use the saved annual rates or original archive.")
    if not path.exists():
        path.write_bytes(content)
    return data


def series(code, raw, record):
    """Discard horizontal sigmas >5 mm, flag discontinuities in horizontal position."""
    import numpy as np

    xy = np.full((END - START, 2), np.nan)
    prior = -1
    for line in raw.splitlines()[1:]:
        parts = line.split()
        if len(parts) != 23 or parts[0].decode() != code:
            raise ValueError(f"unexpected station or columns at {code}")
        day = int(parts[3])
        if day <= prior:
            raise ValueError(f"unordered tenv3 at {code}")
        prior = day
        if not START <= day < END or not all(0 < float(s) <= .005 for s in parts[14:16]):
            continue
        if distance(record["position"], tuple(map(float, parts[20:22]))) > 1.:
            continue  # A reused or misassigned code is not a displacement.
        xy[day-START] = (float(parts[7]) + float(parts[8]), float(parts[9]) + float(parts[10]))
    changes = [(date.fromisoformat(d) - MJD).days - START for d in record["steps"]]
    return xy, breaks(xy, changes)


def breaks(xy, changes):
    """A break on day t prevents using a difference with start < t ≤ end."""
    import numpy as np

    flags = np.zeros(len(xy), dtype=bool)
    for day in changes:
        if 0 <= day < len(xy):
            flags[day] = True
    # Compare 7-day windows either side of a possible jump. No inference
    # about what caused the change. Gaps over a month also split a series.
    seen = np.flatnonzero(np.isfinite(xy).all(axis=1))
    flags[seen[1:][np.diff(seen) > 30]] = True
    win = np.lib.stride_tricks.sliding_window_view(xy, 7, axis=0)
    good = np.isfinite(win[:, 0]).sum(axis=1) >= 4
    i = np.flatnonzero(good[:-7] & good[7:])
    offset = np.nanmedian(win[i+7], axis=2) - np.nanmedian(win[i], axis=2)
    flags[i[np.linalg.norm(offset, axis=1) > .015]+7] = True
    return flags.cumsum()


def annual_differences(projection, years, breaks):
    """All usable pairs have the same lag and enough shared daily fixes."""
    import numpy as np

    delta = (projection[LAG:] - projection[:-LAG]) * 1000 * 365.25 / LAG
    counts = np.r_[0, np.cumsum(np.isfinite(projection))]
    common = (counts[LAG+1:] - counts[:-(LAG+1)] >= 270)
    valid = np.isfinite(delta) & common & (years[LAG:] == years[:-LAG] + 1)
    clean = valid.copy()
    for flags in breaks:
        clean &= flags[LAG:] == flags[:-LAG]
    return delta, valid, clean


def tonga(data, years):
    """Post-inspection single-station displacement check, not strain or slip."""
    import numpy as np

    xy, flags = data["TONG"]
    delta, _, clean = annual_differences(xy[:, 0], years, [flags])
    out = {}
    # Conservative windows inside the published phases of Mitsui et al.
    for label, lo, hi in [("before", "2002-03-01", "2006-05-01"),
                          ("during", "2009-10-01", "2013-01-01"),
                          ("after", "2014-01-01", "2018-01-01")]:
        first, stop = [(date.fromisoformat(d)-MJD).days - START for d in (lo, hi)]
        start = np.arange(len(delta))
        speeds = delta[clean & (start >= first) & (start+LAG+6 < stop)]
        out[label] = {"start": lo, "end_exclusive": hi, "daily_pairs": len(speeds),
                      "east_mm_yr": round(float(np.median(speeds)), 3) if len(speeds) >= MIN_PAIRS else None}
    return out


def boundary_displacements(projection, years, flags):
    """Direct changes across each era boundary, without integrating rates.

    Pair equally distant calendar years on either side of the boundary.
    Retain every supported lag. Overlapping changes are not additive.
    """
    import numpy as np

    changes = []
    counts = np.r_[0, np.cumsum(np.isfinite(projection))]
    for boundary, limit in ((2000, 14), (2014, 12)):
        for j in range(limit):
            first, last = boundary - 1 - j, boundary + j
            lag = (last-first)*LAG
            lo, hi = np.searchsorted(years, [first, first+1])
            start = np.arange(lo, min(hi, len(years)-lag))
            end = start+lag
            valid = (years[end] == last) & (counts[end+1]-counts[start] >= 270*(last-first))
            for f in flags:
                valid &= f[start] == f[end]
            mm = 1000*(projection[end] - projection[start])
            good = mm[valid & np.isfinite(mm)]
            if len(good) >= MIN_PAIRS:
                changes.append({"from": first, "to": last, "days": lag,
                                "matches": len(good), "shortening_mm": round(float(np.median(good)), 4)})
    return changes


def rates(a, b, sites, data, years):
    """Median common-day shortening in mm/yr, positive toward each other."""
    import numpy as np

    pa, pb = sites[a]["position"], sites[b]["position"]
    x, fx = data[a]
    y, fy = data[b]
    # Sum along the two *inward* tangents. Their signs differ for common
    # translation on a short baseline. Pure rigid rotation cancels.
    projection = x @ tangent(pa, pb) + y @ tangent(pb, pa)
    delta, valid, clean = annual_differences(projection, years, [fx, fy])
    annual = {}
    # A step on day t is assessed using observations through t+6. Keep
    # a separate estimate that never reads January of the target year.
    cutoff = np.r_[years[LAG+6:] == years[LAG:-6], np.zeros(6, dtype=bool)]
    for year in np.unique(years[LAG:][valid]):
        rows = years[LAG:] == year
        def median(mask):
            values = delta[mask & rows]
            return round(float(np.median(values)), 4) if len(values) >= MIN_PAIRS else None

        raw = median(valid)
        if raw is not None:
            annual[str(year)] = [median(clean), raw, int((clean & rows).sum()), int((valid & rows).sum()),
                                 median(clean & cutoff)]
    return annual, boundary_displacements(projection, years, (fx, fy)) if annual else []


def derive(book, verify):
    import numpy as np

    sites = book["stations"]
    data = {k: series(k, load(k, r, book["base"], verify), r) for k, r in sites.items()}
    years = np.array([(MJD + timedelta(days=d)).year for d in range(START, END)])
    positions = {s: np.flatnonzero(np.isfinite(x[:, 0])) for s, (x, _) in data.items()}
    daily = {s: [int(years[i[0]]), int(years[i[-1]]), len(i)] if len(i) else None
             for s, i in positions.items()}
    candidates = set()
    for center in book["cells"]:
        nearby = sorted(s for s, r in sites.items() if distance(center, r["position"]) <= 500.)
        candidates.update(itertools.combinations(nearby, 2))
    pairs = {}
    for a, b in sorted(candidates):
        length = distance(sites[a]["position"], sites[b]["position"])
        if 30 <= length <= 600:
            annual, changes = rates(a, b, sites, data, years)
            if annual:
                pairs[a+"-"+b] = {"km": round(length, 5), "rates": annual,
                                  "boundary_displacements": changes}
    return {"tonga_check": tonga(data, years),
            "station_fields": ["first_year", "last_year", "accepted_days"], "stations": daily,
            "year_fields": ["screened_mm_yr", "raw_mm_yr", "screened_pairs", "raw_pairs", "prior_mm_yr"],
            "pairs": pairs}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--verify", action="store_true")
    args = parser.parse_args()
    book = json.loads(MANIFEST.read_text())
    if not args.verify:
        CACHE.mkdir(parents=True, exist_ok=True)
    output = derive(book, args.verify)
    if args.verify:
        if output != json.loads((STUDY / "gps-baselines.json").read_text()):
            raise ValueError("annual baseline rates changed")
        print("Verified daily GNSS inputs and annual rates.")
    else:
        print(json.dumps(output, sort_keys=True, separators=(",", ":"), allow_nan=False))


if __name__ == "__main__":
    main()
