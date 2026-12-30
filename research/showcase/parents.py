"""Offline reconciliation of raw ETAS on the six-control archive. No fits."""

import argparse
import csv
from datetime import date, timedelta
import hashlib
import json
from math import acos, asin, cos, exp, hypot, isclose, log, log1p, pi, radians, sin, sqrt
from pathlib import Path
import struct
import subprocess

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
FILES = json.loads((HERE / "inputs.json").read_text())["files"]
EPOCH = date(1970, 1, 1)
LAST = date(2026, 12, 22)
CELLS, CHUNK, WIDTH = 130392, 24, 5
KM = sqrt(4 * pi * 6371**2 / CELLS)
SINGLE, INT = struct.Struct("<f"), struct.Struct("<I")


def require(ok, msg):
    if not ok:
        raise ValueError(msg)


def pinned(name):
    path = ROOT / name
    require(not path.is_symlink(), name)
    with path.open("rb") as f:
        require(hashlib.file_digest(f, "sha256").hexdigest() == FILES[name]["sha256"], name)
    return path


def parents():
    for table in ("history", "catalog", "confirm-2026"):
        with pinned(f"data/{table}.csv").open(newline="") as f:
            for e in csv.DictReader(f):
                m = float(e["mag"])
                if 4.95 <= m < 5:
                    s = e["time"]
                    d = date.fromisoformat(s[:10])
                    require(d < LAST, s)
                    t = (d-EPOCH).days + (int(s[11:13])*3600 + int(s[14:16])*60 + float(s[17:-1])) / 86400
                    yield e["id"], t, m, float(e["latitude"]), float(e["longitude"])


def rings():
    start = 0
    for i in range(320):
        n = round(640 * sin(pi * (i+0.5) / 320))
        yield start, n, asin((2*start+n) / CELLS - 1)
        start += n
    require(start == CELLS, "wrong grid")


def samples(e):
    """Quadrature offsets for one historical source, independent of forecast fit."""
    _, _, m, lat, lon = e
    far = 100 + 4 * 10**(0.5*m - 1.8)
    lat, lon = radians(lat), radians(lon)
    for start, width, a in rings():
        if abs(a-lat)*6371 > far+KM:
            continue
        for j in range(width):
            b = (2*pi*(j+0.5)/width - pi) - lon
            dot = sin(a)*sin(lat) + cos(a)*cos(lat)*cos(b)
            r = 6371 * acos(min(1., max(-1., dot)))
            if r >= far+KM:
                continue
            u = cos(a)*sin(b)
            v = cos(lat)*sin(a) - sin(lat)*cos(a)*cos(b)
            scale = r/max(1e-12, hypot(u, v))
            k = 6 if r < 1.5*KM else 2 if r < 3*KM else 1
            shifts = [((i+0.5)/k-0.5)*KM for i in range(k)]
            ds = [hypot(u*scale+x, v*scale+y) for x in shifts for y in shifts]
            at = [f32(sqrt(r/far)*1024) for r in ds if r < far]
            if at:
                yield start+j, k*k, at


def f32(x):
    return SINGLE.unpack(SINGLE.pack(x))[0]


def weights(m, x, cells):
    """Next engine.rs: 1,024 distance steps with binary32 interpolation."""
    far = 100 + 4 * 10**(0.5*m - 1.8)
    q, size = exp(x[7]), exp(2*x[5]+x[6]*(m-5))
    inside = 1 - exp(-q*log1p(far*far/size))
    table, parts = {}, {}

    def value(i):
        if i not in table:
            r = far*(i/1024)**2
            table[i] = f32(exp(-(1+q)*log1p(r*r/size)))
        return table[i]

    for cell, n, at in cells:
        total = 0.
        for p in at:
            i = int(p)
            a = value(i)
            b = f32(a + f32((p-i)*f32(value(i+1)-a)))
            total = f32(total+b)
        parts[cell] = f32(total*f32(1/n))
    norm = sum(parts.values())
    parts = {i: f32(w/norm*inside) for i, w in parts.items()}
    require(isclose(sum(parts.values()), inside, rel_tol=1e-7), "kernel mass")
    return parts


def source_map(events, starts, h, x):
    """A sparse table of trigger contributions, including unsampled cell-issues."""
    c, p = exp(x[3]), exp(x[4])
    def left(age):
        return exp(-p*log1p(age/c))

    by_cell, mass, used = {}, 0., 0
    for (name, time, m, _, _), cells in events:
        if time >= starts[-1] or time < starts[0]-3650:
            continue
        weight = weights(m, x, cells)
        own = exp(x[1]+x[2]*(m-5))
        due = {t: own*(left(t-time)-left(t-time+h)) for t in starts if t-3650 <= time < t}
        if not due:
            continue
        mass += sum(due.values())*sum(weight.values())
        used += 1
        for cell, part in weight.items():
            by_cell.setdefault(cell, []).append((name, part, due))
    return by_cell, mass, used


def rows(h):
    """Decode one block at a time from the archive of flat Spot records."""
    name = f".cache/next/spots-{h}-2026-1.json"
    require(not (ROOT / name.replace("/next/", "/soon/")).exists(), "unexpected shadow file")
    buf = pinned(name).read_bytes()
    pos = 1
    # The pinned file contains one outer list of lists of flat dictionaries.
    for y in range(1992, 2027, 2):
        end = buf.index(b"]", pos) + 1
        if y >= 2000:
            yield y, json.loads(buf[pos:end])
        pos = end+1
    require(pos == len(buf), "bad archive length")


def first_channel(h, y, i, n):
    path = ROOT / f".cache/showcase/v1/world-{h}-{y}-{i:03}.zst"
    length = n*CELLS*4
    with subprocess.Popen(["zstd", "-dcq", path], stdout=subprocess.PIPE) as proc:
        channel = proc.stdout.read(length)
        size = len(channel)
        while data := proc.stdout.read(1 << 20):
            size += len(data)
        require(proc.wait() == 0 and size == length*WIDTH, f"incomplete grid {path.name}")
    return channel


def gridded(h, y, starts, spots, n):
    """Read ETAS at archive draws from the XOR-differenced census."""
    require(n == len(starts) or n % CHUNK == 0, "partial chunk")
    grouped = [[] for _ in range(n)]
    for i, s in enumerate(spots):
        j = int(s["issue"]-starts[0])//h
        require(0 <= j < len(starts) and starts[j] == s["issue"], "unaligned draw")
        if j < n:
            grouped[j].append((i, s["cell"]))
    found = {}
    for k in range(0, n, CHUNK):
        width = min(CHUNK, len(starts)-k)
        data = first_channel(h, y, k, width)
        for j, draws in enumerate(grouped[k:k+width]):
            for i, cell in draws:
                word = 0
                offset = cell*width
                for a in range(offset, offset+j+1):
                    word ^= INT.unpack_from(data, a*4)[0]
                found[i] = SINGLE.unpack(INT.pack(word))[0]
    return found


def empty():
    return dict(rows=0, hits=0, touched=0, touchedHits=0, above1eMinus5=0,
                hitLog=0., expected=0., maxAbsLog=0., worst=None)


def add(stats, s, ratio, delta, info):
    hit = s["event"] is not None
    stats["rows"] += 1
    stats["hits"] += int(hit)
    stats["touched"] += int(bool(info["sources"]))
    stats["touchedHits"] += int(hit and bool(info["sources"]))
    stats["above1eMinus5"] += int(abs(ratio) > 1e-5)
    if hit:
        stats["hitLog"] += ratio
    stats["expected"] += s["mass"]*delta
    if abs(ratio) > stats["maxAbsLog"]:
        stats.update(maxAbsLog=abs(ratio), worst=dict(info, logRatio=ratio))


def block(h, y, spots, events, all_grids):
    start = date(y, 1, 1)
    stop = LAST if y == 2026 else date(y+2, 1, 1)
    starts = range((start-EPOCH).days, (stop-EPOCH).days-h+1, h)
    model = json.loads(pinned(f".cache/outlook/windows/{y}/outlook-model.json").read_bytes())
    require(model["trained_through"][:10] == start.isoformat(), "wrong training end")
    x = next(f["parameters"] for f in model["horizons"] if f["days"] == h)
    sparse, mass, used = source_map(events, starts, h, x)
    n = len(starts) if all_grids or y == 2000 else 432 if h == 1 and y == 2002 else 0
    grid = gridded(h, y, starts, spots, n)
    threshold, direct, residual = empty(), empty(), empty()
    for i, s in enumerate(spots):
        t, cell, live = int(s["issue"]), s["cell"], s["live"]
        if cell not in sparse and i not in grid:
            threshold["rows"] += 1
            threshold["hits"] += int(s["event"] is not None)
            continue
        extra = {name: weight*due[t] for name, weight, due in sparse.get(cell, []) if t in due}
        amount = sum(extra.values())
        reduced = live-amount
        require(0 < reduced <= live, f"unexplained nonpositive count at {cell} {t}")
        info = dict(day=str(EPOCH+timedelta(t)), cell=cell, row=i, hit=s["event"] is not None,
                    archived=live, sources=extra, removed=amount)
        add(threshold, s, log(reduced/live), -amount, info)
        if i in grid:
            raw = grid[i]
            info["census"] = raw
            add(direct, s, log(raw/live), raw-live, info)
            add(residual, s, log(raw/reduced), raw-reduced, info)
    require(threshold["hits"]*7 == len(spots), "expected six controls per event")
    result = dict(days=h, start=y, issues=len(starts), parents=used, allCellsParentMass=mass,
                  threshold=threshold)
    if n:
        require(direct["rows"] == len(grid), "incomplete sample")
        result.update(checkedIssues=n, census=direct, residual=residual)
    return result


def crosscheck(results):
    """Check the independent reading of complete grids against the Rust audit."""
    for b in results:
        if b.get("checkedIssues") != b["issues"]:
            continue
        path = HERE / f"results/checks/{b['start']}-{b['days']}.json"
        if not path.is_file():
            continue
        check = json.loads(path.read_bytes())
        raw = check["reconstructed"]["ETAS"]
        own = b["census"]
        require(check["rows"] == own["rows"] and check["events"] == own["hits"], path)
        require(raw["above_1e_5"] == own["above1eMinus5"], path)
        for a, k in [("max_log", "maxAbsLog"), ("hit_term", "hitLog"), ("extra_expected", "expected")]:
            require(isclose(raw[a], own[k], rel_tol=1e-10, abs_tol=1e-10), path)


def run(all_grids):
    events = [(e, list(samples(e))) for e in parents()]
    results = [block(h, y, spots, events, all_grids)
               for h in (1, 7, 30) for y, spots in rows(h)]
    require(len(results) == 42, "incomplete archive")
    crosscheck(results)
    return dict(parentRecords=len(events), allGrids=all_grids, blocks=results)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--all-grids", action="store_true", help="require the full census")
    parser.add_argument("--check", action="store_true", help="compare with the retained report")
    args = parser.parse_args()
    doc = run(args.all_grids)
    if args.check:
        report = HERE / ("parents-all.json" if args.all_grids else "parents.json")
        require(doc == json.loads(report.read_text()), "report differs")
        print(f"Verified 42 archive blocks and {sum('census' in b for b in doc['blocks'])} grid comparisons")
    else:
        print(json.dumps(doc, indent=2, sort_keys=True, allow_nan=False))


if __name__ == "__main__":
    main()
