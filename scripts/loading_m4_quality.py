"""Audit reported metadata in the one-degree cells using archived ComCat rows."""
from collections import Counter
import csv
import hashlib
import io
import json
from math import floor, isfinite
from statistics import median

if __package__:
    from . import loading_cluster_comcat as com
else:
    import loading_cluster_comcat as com

ERAS = ((1990,1999),(2000,2013),(2014,2025))
FIELDS = ("nst","magNst","gap","rms","horizontalError","depthError","magError","dmin")


def selected(lat,lon,depth,centers):
    """Same cell boundaries and depth interval as the Global CMT targets."""
    return 70.<depth<=150. and (floor(lat+.5),(floor(lon+.5)+180)%360-180) in centers


def panel(centers):
    """Digest the exact compact-table prefixes used in the sequence study."""
    wanted = {}
    for name,(n,sha) in com.INPUTS.items():
        with (com.ROOT/name).open("rb") as f:
            header = next(f)
            digest = hashlib.sha256(header)
            typed = b"mag_type" in header
            for _ in range(n):
                line = next(f)
                digest.update(line)
                uid,t,y,x,z,m,*tail = line.rstrip().split(b",",6)
                if not b"1990"<=t<b"2026":
                    raise ValueError("unexpected compact interval")
                if not 70.<float(z)<=150.:
                    continue
                if selected(float(y),float(x),float(z),centers):
                    key = uid.decode()
                    if key in wanted:
                        raise ValueError("duplicate local id")
                    wanted[key] = (t.decode(),float(y),float(x),float(z),float(m),
                                   tail[0].decode() if typed else None)
            if digest.hexdigest()!=sha:
                raise ValueError("compact digest mismatch")
    return wanted


def archive(centers):
    """Read only the 144 pinned quarters, with one raw row per local event."""
    book = json.loads((com.ROOT/"data/sources.json").read_text())
    found = {}
    for year in range(1990,2026):
        key = "comcat_small" if year<=2014 else "comcat_full"
        for q in range(1,5):
            name = f"m40_{year}q{q}.csv"
            data = (com.ROOT/".cache/sources"/key/name).read_bytes()
            if hashlib.sha256(data).hexdigest()!=book[key]["files"][name]["sha256"]:
                raise ValueError("raw digest mismatch for "+name)
            rows = csv.reader(io.StringIO(data.decode("utf-8")))
            header = next(rows)
            if header[:6]!=["time","latitude","longitude","depth","mag","magType"]:
                raise ValueError("unexpected ComCat columns")
            for fields in rows:
                t,y,x,z,m = fields[:5]
                if not "1990"<=t<"2026" or not z or not 70.<float(z)<=150.:
                    continue
                if not selected(float(y),float(x),float(z),centers):
                    continue
                if not (4.<=float(m)<4.75 or float(m)>=4.8):
                    continue
                row = dict(zip(header,fields,strict=True))
                uid = row["id"]
                if uid in found and found[uid]!=row:
                    raise ValueError("conflicting raw ids")
                found[uid] = row
    return found


def verify(wanted,found):
    if wanted.keys()!=found.keys():
        raise ValueError("local id set changed")
    for uid,(t,y,x,z,m,typ) in wanted.items():
        row = found[uid]
        if (row["time"]!=t or (typ is not None and row["magType"]!=typ)
                or (y,x,z,m)!=tuple(float(row[k]) for k in ("latitude","longitude","depth","mag"))):
            raise ValueError("compact and raw rows disagree")


def summarize(rows):
    out = {"n":len(rows),"mag_type":dict(Counter(r["magType"] for r in rows)),
           "whole_km":sum(float(r["depth"]).is_integer() for r in rows)}
    for field in FIELDS:
        values = [float(r[field]) for r in rows if r[field]]
        if not all(map(isfinite,values)):
            raise ValueError("nonfinite reported quality")
        out[field] = {"n":len(values),"median":median(values) if values else None}
    return out


def compare(centers):
    cells = set(map(tuple,centers))
    wanted = panel(cells)
    found = archive(cells)
    verify(wanted,found)
    out = {"quarters":144,"joined":len(found),"eras":ERAS,"small":[],"large":[],"mb45":[]}
    for start,stop in ERAS:
        rows = [v for v in found.values() if start<=int(v["time"][:4])<=stop]
        out["small"].append(summarize([v for v in rows if 4.<=float(v["mag"])<4.75]))
        out["large"].append(summarize([v for v in rows if float(v["mag"])>=4.8]))
        out["mb45"].append(summarize([v for v in rows if v["magType"]=="mb" and float(v["mag"])==4.5]))
    return out
