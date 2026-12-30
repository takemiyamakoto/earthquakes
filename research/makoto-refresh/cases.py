"""Six days for the page, chosen by the rule in DISPLAY.md."""

import csv
import json
import struct
import zlib
from base64 import b64encode
from datetime import datetime, timedelta

import numpy as np

import assess
import events as ev
import hourly
import learners as le
import physics as ph
import score
import seal
from events import HOURS, OUT, REGION, ROOT, N

MODE = "prompt"
KM = 400.0
SIDE = 96


def relief():
    """The project's checked-in ETOPO grid, a plain 8-bit gray PNG."""
    raw = (ROOT / "public/earth/elevation.png").read_bytes()
    at, data = 8, b""
    while at < len(raw):
        size, kind = struct.unpack(">I4s", raw[at : at + 8])
        body = raw[at + 8 : at + 8 + size]
        if kind == b"IHDR":
            w, h, depth, color = struct.unpack(">IIBB", body[:10])
            assert (depth, color) == (8, 0)
        data += body if kind == b"IDAT" else b""
        at += size + 12
    lines = np.frombuffer(zlib.decompress(data), np.uint8).reshape(h, w + 1)
    out = np.zeros((h, w), np.uint8)
    up = np.zeros(w, int)
    for y, line in enumerate(lines):
        kind, x = line[0], line[1:].astype(int)
        if kind == 0:
            row = x
        elif kind == 1:
            row = np.cumsum(x) % 256
        elif kind == 2:
            row = (x + up) % 256
        else:
            row = np.zeros(w, int)
            left = corner = 0
            for i, (v, b) in enumerate(zip(x.tolist(), up.tolist())):
                if kind == 3:
                    guess = (left + b) // 2
                else:
                    q = left + b - corner
                    da, db, dc = abs(q - left), abs(q - b), abs(q - corner)
                    guess = left if da <= db and da <= dc else b if db <= dc else corner
                left = (v + guess) % 256
                row[i], corner = left, b
        out[y] = up = row
    return out


def names():
    out = {}
    with (ROOT / "data/catalog.csv").open() as f:
        for r in csv.DictReader(f):
            out[r["time"]] = r["place"]
    return out


def stamp(t):
    return (datetime(1970, 1, 1) + timedelta(days=float(t))).isoformat(timespec="seconds") + "Z"


def totals(y):
    with np.load(score.path(y, MODE)) as z:
        j = score.MODELS.index("makoto")
        e = z["e_day"] - z["days"][0]
        return z["days"], np.bincount(e, z["gain"][j], minlength=len(z["days"])) - z["extra"][j].sum(1)


def picks():
    out = []
    for period, years in (("2014–25", assess.PHASES["replay"]), ("2026", (2026,))):
        days, change = map(np.concatenate, zip(*(totals(y) for y in years)))
        order = np.lexsort((days, change))
        for name, at in (("Largest gain", -1), ("Middle day", len(order) // 2), ("Largest loss", 0)):
            d = order[at]
            out.append((period, name, int(days[d]), float(change[d]), len(order)))
    return out


def grids(day):
    """Hourly rates of the two forecasts in every cell of one day."""
    y = int(np.datetime64(int(day), "D").astype("datetime64[Y]").astype(int)) + 1970
    y -= y % 2
    b, fit = ev.block(y), ph.model(y, MODE)
    v = np.array(fit["v"])
    base = next(m for d, m in ev.records.source(1, y) if d["t"] == day)
    total, hours = ev.shapes(day, np.arange(N))
    still = base[:, None] * ph.shares(base, total, hours, fit["eta"])
    new = np.exp(v[7]) * still
    t = b[f"{MODE}_trig"]
    mine = np.flatnonzero(np.floor(t[:, 0]) == day)
    k0 = ev.first_hour(t[:, 5], day)
    c = np.exp(v[2])
    for i in mine:
        ids = b["spots"][b[f"{MODE}_spot"][b[f"{MODE}_i"] == i]] % N
        box = ev.offsets(np.full(len(ids), t[i, 1]), np.full(len(ids), t[i, 2]), ids)
        f = ph.yields(t[i, 4], v) * ev.mass(box, np.full(len(ids), ph.scale2(t[i, 4], v)))
        x = day + np.arange(k0[i], HOURS) / HOURS - t[i, 0]
        new[np.ix_(ids, np.arange(k0[i], HOURS))] += f[:, None] * (ph.omori(x + 1 / HOURS, c, v[3]) - ph.omori(x, c, v[3]))
    r, up = score.corrected(y, MODE, seal.verify()["strength"][MODE])
    on = r["day"] == day
    np.testing.assert_allclose(new[r["cell"][on], r["hour"][on]], r["rate"][on], rtol=1e-6)
    new[r["cell"][on], r["hour"][on]] *= up[on, le.KINDS.index("makoto")]
    return y, b, t[mine], k0[mine], still, new


def case(period, name, day, change, among, land, places):
    y, b, trig, k0, still, new = grids(day)
    spot = b["spots"][b["event"]]
    e = np.flatnonzero(spot // N == day)
    n = np.zeros((N, HOURS))
    np.add.at(n, (spot[e] % N, b["e_hour"][e]), 1)
    part = (n * np.log(new / still) - new + still).sum(1)
    np.testing.assert_allclose(part.sum(), change, atol=1e-6)
    lat, lon, wide, high = ev.cells()
    center = int(np.abs(part).argmax())
    at = ev.nearby(lat[[center]], lon[[center]], [KM])[1]
    off = ev.offsets(np.full(len(at), lat[center]), np.full(len(at), lon[center]), at)
    x = ev.catalog()
    full = x[(x[:, 0] >= day) & (x[:, 0] < day + 1) & (x[:, 4] >= 5)]
    ids = ev.cell(full[:, 1], full[:, 2])
    near = np.isin(ids, at)

    def flat(la, lo):
        east = ev.R * np.cos(np.deg2rad(lat[center])) * np.deg2rad((lo - lon[center] + 180) % 360 - 180)
        return east, ev.R * np.deg2rad(la - lat[center])

    grid = (np.arange(SIDE) + 0.5) / SIDE * 2 - 1
    span = KM * 1.06
    la = lat[center] - grid * np.rad2deg(span / ev.R)
    lo = lon[center] + grid * np.rad2deg(span / ev.R / np.cos(np.deg2rad(lat[center])))
    row = np.clip(((90 - la) / 180 * land.shape[0]).astype(int), 0, land.shape[0] - 1)
    col = (((lo + 180) % 360) / 360 * land.shape[1]).astype(int)
    cx, cy = flat(lat[at], lon[at])

    def digits(v):
        return [[float(f"{q:.3g}") for q in r] for r in v]

    big = full[near][np.argmax(full[near][:, 4])] if near.any() else full[np.argmax(full[:, 4])]
    place = next((p for s, p in places.items() if s[:19] + "Z" == stamp(big[0])), None)
    return dict(
        period=period, name=name, day=stamp(day)[:10], change=round(change, 4), among=among,
        world=dict(events=len(full), midnight=round(float(still.sum()), 3), updated=round(float(new.sum()), 3)),
        center=[round(float(lat[center]), 3), round(float(lon[center]), 3)],
        largest=dict(time=stamp(big[0]), mag=float(big[4]), lat=float(big[1]), lon=float(big[2]), place=place),
        cells=[[round(float(q), 1) for q in r] for r in np.column_stack((cx, cy, wide[at], high[at]))],
        midnight=digits(still[at]), updated=digits(new[at]),
        events=[
            dict(hour=round(float((r[0] - day) * 24), 3), mag=float(r[4]), cell=int(np.flatnonzero(at == i)[0]), x=round(float(q[0]), 1), y=round(float(q[1]), 1))
            for r, i, q in zip(full[near], ids[near], np.column_stack(flat(full[near][:, 1], full[near][:, 2])))
        ],
        known=sorted(int(k) for k, r in zip(k0, trig) if np.hypot(*flat(r[1], r[2])) < KM),
        relief=b64encode(land[np.ix_(row, col)].tobytes()).decode(),
        side=SIDE, km=KM, span=span,
    )


if __name__ == "__main__":
    land, places = relief(), names()
    out = [case(*p, land, places) for p in picks()]
    (OUT / "cases.json").write_text(json.dumps(out, separators=(",", ":")) + "\n")
    for c in out:
        print(c["period"], c["name"], c["day"], c["change"], c["center"], c["largest"], len(c["cells"]), "cells", len(c["events"]), "events", c["world"])
