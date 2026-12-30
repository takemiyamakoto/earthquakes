"""Read a dated local estimate entirely offline with Python 3 standard library."""

import argparse
from base64 import b64decode
from datetime import datetime, timedelta
from functools import cache
import json
import math
from pathlib import Path
import struct

HERE = Path(__file__).resolve().parent


@cache
def data():
    with (HERE / "results/snapshot.json").open() as f:
        return json.load(f)


@cache
def rates(h):
    d = data()["days"][str(h)]
    base = struct.unpack("<130392f", b64decode(d["raw"], validate=True))
    extra = dict(zip(d["cells"], d["updates"], strict=True))
    return d["q"], base, extra


def selected(lat, lon):
    if not -90 <= lat <= 90 or not -180 <= lon <= 180:
        raise ValueError("Latitude or longitude outside range")
    a = math.radians(lat)
    limit = math.sin(75 / 6371) ** 2
    offset = 0
    for width in data()["widths"]:
        b = math.asin((2 * offset + width) / 130392 - 1)
        d = math.sin((a - b) / 2) ** 2
        if d <= limit:
            for k in range(width):
                dl = (k + 0.5) * 360 / width - 180 - lon
                if (
                    d + math.cos(a) * math.cos(b) * math.sin(math.radians(dl) / 2) ** 2
                    <= limit
                ):
                    yield offset + k
        offset += width


def estimate(lat, lon, h):
    q, base, extra = rates(h)
    ids = list(selected(lat, lon))
    m = math.fsum(base[i] for i in ids)
    t = math.fsum(extra.get(i, base[i]) for i in ids)
    d = data()["source"]
    start = datetime.fromisoformat(d["issue"].replace("Z", "+00:00"))
    return dict(
        status="Unscored research snapshot, no live updates or safety interpretation",
        lat=lat,
        lon=lon,
        radiusKm=150,
        reportedMagnitudeAtLeast=5,
        issue=d["issue"],
        endExclusive=(start + timedelta(days=h)).isoformat(),
        cut=d["cut"],
        received=d["received"],
        days=h,
        expected=m,
        chance=-math.expm1(-q * m),
        experimentalM3Chance=-math.expm1(-q * t),
        affected=sum(i in extra for i in ids),
        cells=ids,
    )


def fixtures():
    cities = json.loads((HERE / "neighborhood/panel.json").read_bytes())["cities"]
    pts = [(c["lat"], c["lon"]) for c in cities] + [
        (0, 180),
        (0, -180),
        (90, 0),
        (-90, 178),
    ]
    return [estimate(a, b, h) for a, b in pts for h in (1, 7, 30)]


if __name__ == "__main__":
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--lat", required=True, type=float)
    p.add_argument("--lon", required=True, type=float)
    p.add_argument("--days", type=int, choices=(1, 7, 30), default=7)
    p.add_argument("--json", action="store_true")
    args = p.parse_args()
    try:
        result = estimate(args.lat, args.lon, args.days)
    except ValueError as e:
        p.error(str(e))
    if args.json:
        print(json.dumps(result, indent=2))
    else:
        print(result["status"])
        print(result["issue"], "to", result["endExclusive"], "exclusive")
        print(
            f"Estimated chance of at least one reported M5+ within 150 km of ({args.lat}, {args.lon}) is {result['chance']:.4%}."
        )
        print(
            f"Expected count {result['expected']:.6g} from {len(result['cells'])} cell centers. Soon with clustering factor."
        )
        print(
            "Reports through", result["cut"], "UTC. Reports can be missing or revised."
        )
