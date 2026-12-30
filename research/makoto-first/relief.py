"""Read a subset of Atlas's numerical ETOPO grid for geographic context."""

import base64
import csv
import math
from datetime import date
import struct
import zlib

from observations import ROOT, OUT, SAVE, READ, HERE, a


def samples(path):
    # Decode the exact uint8 observations used in the Atlas projection.
    data = path.read_bytes()
    assert data[:8] == bytes.fromhex("89504e470d0a1a0a")
    offset = 8
    compressed = bytearray()
    while offset < len(data):
        length, kind = struct.unpack_from(">I4s", data, offset)
        chunk = data[offset + 8 : offset + 8 + length]
        assert (
            zlib.crc32(kind + chunk)
            == struct.unpack_from(">I", data, offset + 8 + length)[0]
        )
        if kind == b"IHDR":
            assert struct.unpack(">IIBBBBB", chunk) == (4096, 2048, 8, 0, 0, 0, 0)
        if kind == b"IDAT":
            compressed += chunk
        offset += 12 + length
    raw = zlib.decompress(compressed)
    assert len(raw) == 2048 * 4097
    prev = bytearray(4096)
    for j in range(2048):
        mode = raw[j * 4097]
        assert mode <= 4
        row = bytearray(raw[4097 * j + 1 : 4097 * (j + 1)])
        if mode:
            left = up_left = 0
            for k, (code, up) in enumerate(zip(row, prev)):
                if mode == 1:
                    value = left
                elif mode == 2:
                    value = up
                elif mode == 3:
                    value = (left + up) // 2
                else:
                    pa, pb, pc = (
                        abs(up - up_left),
                        abs(left - up_left),
                        abs(left + up - 2 * up_left),
                    )
                    value = (
                        left if pa <= pb and pa <= pc else up if pb <= pc else up_left
                    )
                row[k] = left = (code + value) & 255
                up_left = up
        yield j, row
        prev = row


def region():
    src = ROOT / "public/earth/elevation.png"
    left, top = 3770, 1060
    width, height = 316, 252
    tile = bytearray()
    for j, row in samples(src):
        if j >= top + height:
            break
        if j >= top:
            tile += row[left : left + width]
    assert len(tile) == width * height
    return dict(
        w=width,
        h=height,
        left=left,
        top=top,
        source=a.digest(src),
        data=base64.b64encode(tile).decode(),
    )


def events():
    center = READ(HERE / "why/results.json")["extension"]["revised"]["comparisons"][
        "matched"
    ]["influences"]["worst"]["cell"]
    lat, lon = center["lat"], center["lon"]
    events = []
    # Match the site's reported M5+ origins in the half-open interval.
    start = date(2026, 9, 28)
    with (ROOT / "data/confirm-2026.csv").open() as f:
        for r in csv.DictReader(f):
            day = (date.fromisoformat(r["time"][:10]) - start).days
            if float(r["mag"]) < 5 or day < 0 or day >= 30:
                continue
            phi, theta = map(float, (r["latitude"], r["longitude"]))
            x, y = math.radians(phi), math.radians(lat)
            km = 6371 * math.acos(
                min(
                    1,
                    max(
                        -1,
                        math.sin(x) * math.sin(y)
                        + math.cos(x)
                        * math.cos(y)
                        * math.cos(math.radians(theta - lon)),
                    ),
                )
            )
            if km <= 300:
                events.append([phi, theta, float(r["mag"]), day])
    return dict(events=events, center=[lat, lon])


if __name__ == "__main__":
    origins = events()
    SAVE(OUT / "relief.json", dict(**origins, grid=region()))
    print("Within 300 km by reported epicenter", len(origins["events"]))
