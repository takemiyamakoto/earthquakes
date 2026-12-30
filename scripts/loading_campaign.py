"""Select historical geodetic baselines for the transfer experiment.

Use GPS_ITRF08.gmt, the observed velocities in the GSRM 2.1 compilation
(Kreemer, Blewitt & Klein 2014, doi:10.1002/2014GC005407, section 3,
https://geodesy.unr.edu/GSRM/README). The literature includes campaigns,
continuous observations and other geodetic techniques. Matching source
tags does not guarantee simultaneous observations. Publication years do
not date individual occupations. The compilation adjusts some errors.

Run without flags to fetch a missing file. --verify and select() read
only the pinned local copy. No modeled velocity or strain grids are used.
"""
import argparse
from collections import defaultdict
from dataclasses import dataclass
import hashlib
from itertools import product
import math
from pathlib import Path
from urllib.request import urlopen

if __package__:
    from . import loading_gps as gps
else:
    import loading_gps as gps


URL = "https://geodesy.unr.edu/GSRM/GPS_ITRF08.gmt"
SHA256 = "0809c110aa407d5822b3f6009248aac0f4c7bb4b9cdd4a6c6e621ab34352aed9"
PATH = Path(__file__).resolve().parents[1] / ".cache/loading/transfer/GPS_ITRF08.gmt"


@dataclass(frozen=True)
class Station:
    row: int
    source: str
    code: str
    position: tuple
    east: float
    north: float
    sigma_e: float
    sigma_n: float
    correlation: float

    def project(self, other):
        """Shortening contribution and variance along the inward tangent."""
        e, n = gps.tangent(self.position, other.position)
        x, y = e*self.sigma_e, n*self.sigma_n
        return e*self.east + n*self.north, x*x + y*y + 2*self.correlation*x*y


def parse(data):
    for row, line in enumerate(data.decode("ascii").splitlines(), 1):
        fields = line.split()
        if len(fields) != 9:
            raise ValueError(f"Unexpected GSRM columns on row {row}")
        # GMT psvelo -Se convention. Components in mm/yr, then their
        # standard deviations and the within-site correlation coefficient.
        # https://docs.generic-mapping-tools.org/latest/supplements/geodesy/velo.html
        values = list(map(float, fields[:7]))
        lon, lat, east, north, se, sn, rho = values
        code, source = fields[7:]
        if not (all(map(math.isfinite, values)) and 0 <= lon <= 360
                and abs(lat) <= 90 and min(se, sn) > 0 and abs(rho) <= 1):
            raise ValueError(f"Invalid velocity or position on GSRM row {row}")
        if source == "UNR" or "_PersComm_" in source or max(se, sn) > 10:
            continue
        yield Station(row, source, code, (lat, lon-360 if lon >= 180 else lon),
                      east, north, se, sn, rho)


def read(fetch=False):
    missing = not PATH.exists()
    if missing and fetch:
        with urlopen(URL, timeout=90) as response:
            data = response.read()
    else:
        data = PATH.read_bytes()
    if hashlib.sha256(data).hexdigest() != SHA256:
        raise ValueError("Unexpected digest for GPS_ITRF08.gmt")
    stations = list(parse(data))
    if missing:
        PATH.parent.mkdir(parents=True, exist_ok=True)
        PATH.write_bytes(data)
    return stations


def _result(a, b, da, db, length):
    va, vara = a.project(b)
    vb, varb = b.project(a)
    shortening = va + vb
    # No cross-site covariance in the file. This approximate formal error
    # cannot represent common reference-frame errors or extrapolation.
    sigma = math.sqrt(max(0., vara+varb))
    kind = a.source.partition("_")[2].partition("_")[0]
    label = {"MS": "thesis", "PhD": "thesis", "Thesis": "thesis",
             "Report": "report", "AGUFM": "meeting"}.get(kind, "literature")
    return {"source": a.source, "source_type": label, "sites": [a.code, b.code],
            "rows": [a.row, b.row], "distance_km": [da, db], "length_km": length,
            "shortening_mm_yr": shortening, "shortening_nstrain_yr": 1000*shortening/length,
            "sigma_mm_yr": sigma, "sigma_nstrain_yr": 1000*sigma/length,
            "independent_sites_assumed": True}


def _closest(center, candidates, radius):
    """Search in increasing order of the more distant endpoint."""
    nearby = []
    for station in candidates:
        d = gps.distance(center, station.position)
        if d <= radius:
            nearby.append((d, station))
    seen = defaultdict(list)
    best = chosen = None
    for d, station in sorted(nearby, key=lambda item: item[0]):
        if best is not None and d > best[0]:
            break
        previous = seen[station.source]
        for distance, other in previous:
            if station.code == other.code:
                continue
            length = gps.distance(station.position, other.position)
            if not 30 <= length <= 600:
                continue
            a, b, da, db = station, other, d, distance
            if b.code < a.code:
                a, b, da, db = b, a, db, da
            # Some studies repeat a four-character ID, even at the same
            # coordinates. Retain the original row IDs to break exact ties.
            key = (d, d+distance, a.code, b.code, a.source, a.row, b.row)
            if best is None or key < best:
                best, chosen = key, (a, b, da, db, length)
        previous.append((d, station))
    return None if chosen is None else _result(*chosen)


def select(centers, radius):
    """Nearest same-study pair per (latitude, longitude) in input order.

    Radius and baseline length are surface distances in km. The sign is
    positive in shortening. None represents an unsupported center.
    """
    if not math.isfinite(radius) or radius <= 0:
        raise ValueError("Expected a positive search radius in km")

    def cube(position):
        lat, lon = map(math.radians, position)
        scale = gps.RADIUS/radius
        xy = scale*math.cos(lat)
        return (math.floor(xy*math.cos(lon)), math.floor(xy*math.sin(lon)),
                math.floor(scale*math.sin(lat)))

    # A chord is never longer than its arc. Each Cartesian coordinate
    # differs by at most one bin for a match, even across the date line.
    bins = defaultdict(list)
    for station in read():
        bins[cube(station.position)].append(station)
    result = []
    for lat, lon in centers:
        if not (-90 <= lat <= 90 and -180 <= lon <= 180):
            raise ValueError("Expected signed latitude and longitude")
        x, y, z = cube((lat, lon))
        candidates = (s for dx, dy, dz in product((-1, 0, 1), repeat=3)
                      for s in bins.get((x+dx, y+dy, z+dz), ()))
        result.append(_closest((lat, lon), candidates, radius))
    return result


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--verify", action="store_true", help="require the cached source")
    stations = read(fetch=not parser.parse_args().verify)
    print(f"Verified GSRM 2.1 velocities. {len(stations)} eligible observations "
          f"from {len({s.source for s in stations})} literature sources.")
