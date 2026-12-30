"""Interpolate regional temperature sections for the eleven fixed locations.

Source: P. E. van Keken & C. R. Wilson, doi:10.5281/zenodo.13234021,
CC BY 4.0. See research/loading/slab-temperature.json for provenance.
Run once to fetch the two pinned files, then use --verify offline.
"""
import argparse
import base64
from functools import lru_cache
import hashlib
import json
import math
from pathlib import Path
import struct
from urllib.request import urlopen
from xml.etree import ElementTree
from zipfile import ZipFile
import zlib

ROOT = Path(__file__).resolve().parents[1]
BOOK = json.loads((ROOT / "research/loading/slab-temperature.json").read_text())
CACHE = ROOT / ".cache/loading/thermal-slab/temperatures"
CONFIG = "Subduction_parameters.json"
ARCHIVE = "vankeken_wilson_peps_2023_TF_lowres_minimal.zip"


def segment_for(slab, center):
    """Only the fixed cells with a matching named margin are eligible."""
    lat, lon = center
    site = [lat, (lon+180) % 360-180]
    return next((key for code, cell, key in BOOK["assignments"]
                 if code == slab and cell == site), None)


def parameters(segment):
    return BOOK["segments"][segment].copy()


def read(name, fetch=False):
    path = CACHE / name
    if path.exists() or not fetch:
        raw = path.read_bytes()
    else:
        with urlopen(BOOK["url"] + name + "?download=1", timeout=240) as response:
            raw = response.read()
    if hashlib.sha256(raw).hexdigest() != BOOK["files"][name]:
        raise ValueError(f"unexpected thermal model digest for {name}")
    if not path.exists():
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(raw)
    return raw


@lru_cache(maxsize=1)
def _config():
    return json.loads(read(CONFIG))


@lru_cache(maxsize=1)
def _archive():
    from io import BytesIO
    return ZipFile(BytesIO(read(ARCHIVE)))


def _block(text, offset):
    # This release stores two separate base64 strings, a UInt32 header
    # and concatenated compressed blocks. Offsets count encoded bytes.
    n, = struct.unpack_from("<I", base64.b64decode(text[offset:offset+8]))
    length = 4*((4*(3+n)+2)//3)
    header = base64.b64decode(text[offset:offset+length], validate=True)
    count, block, final, *sizes = struct.unpack(f"<{3+n}I", header)
    begin = offset+length
    body = base64.b64decode(text[begin:begin+4*((sum(sizes)+2)//3)], validate=True)
    raw = bytearray()
    at = 0
    for size in sizes:
        raw.extend(zlib.decompress(body[at:at+size]))
        at += size
    if len(raw) != (count-1)*block+final:
        raise ValueError("unexpected VTU block size")
    return raw


@lru_cache(maxsize=16)
def _mesh(segment, mode):
    import numpy as np
    directory = _config()[segment]["directory"]
    name = {"steady": f"sz_suite_ss/{directory}_minres_2.00.vtu",
            "transient": f"sz_suite_td/{directory}_minres_2.00_cfl_2.00.vtu"}[mode]
    doc = ElementTree.fromstring(_archive().read(ARCHIVE[:-4]+"/"+name))
    if (doc.get("byte_order"), doc.get("header_type"), doc.get("compressor")) != (
            "LittleEndian", "UInt32", "vtkZLibDataCompressor"):
        raise ValueError("unsupported VTU format")
    data = doc.find("AppendedData").text.strip()[1:]
    arrays = {}
    for a in doc.iter("DataArray"):
        fmt = {"Float64": "<f8", "Int64": "<i8", "UInt8": "u1"}[a.get("type")]
        arrays[a.get("Name")] = np.frombuffer(_block(data, int(a.get("offset"))), dtype=fmt)
    points = arrays["Points"].reshape(-1,3)
    t = arrays["Temperature::PotentialTemperature"]
    tri = arrays["connectivity"].reshape(-1,3)
    if (len(points) != len(t) or not np.all(arrays["types"] == 5)
            or not np.all(np.diff(arrays["offsets"], prepend=0) == 3)
            or tri.min() < 0 or tri.max() >= len(t)
            or not np.isfinite(t).all() or not np.isfinite(points).all()):
        raise ValueError("invalid triangular temperature mesh")
    return points[tri,0], -points[tri,1], t[tri]


def _sample(mesh, x, depth):
    """Barycentric interpolation at a point in a native triangle."""
    import numpy as np
    xx, zz, value = mesh
    u, v, w = xx.T
    a, b, c = zz.T
    det = (v-u)*(c-a)-(w-u)*(b-a)
    i = ((x-u)*(c-a)-(depth-a)*(w-u))/det
    j = ((depth-a)*(v-u)-(x-u)*(b-a))/det
    selected = np.flatnonzero((i >= -1e-9) & (j >= -1e-9) & (i+j <= 1.+1e-9))
    if not len(selected):
        return None
    r = selected[0]
    return float((1-i[r]-j[r])*value[r,0]+i[r]*value[r,1]+j[r]*value[r,2])


@lru_cache(maxsize=8)
def _spline(segment):
    """Natural cubic through reported slab points, with depth positive down."""
    import numpy as np
    x, z = np.array(_config()[segment]["slabpoints"], dtype=float).T
    z = -z
    h = np.diff(x)
    slope = np.diff(z)/h
    a = np.diag(2*(h[1:]+h[:-1]))
    a += np.diag(h[1:-1],1) + np.diag(h[1:-1],-1)
    m = np.r_[0., np.linalg.solve(a,6*np.diff(slope)), 0.]
    b = slope-h*(2*m[:-1]+m[1:])/6
    c, d = m[:-1]/2, np.diff(m)/(6*h)

    def section(t):
        i = np.searchsorted(x[1:-1],t)
        s = t-x[i]
        return z[i]+s*(b[i]+s*(c[i]+s*d[i])), b[i]+s*(2*c[i]+s*3*d[i])

    # Bracket the foot of the perpendicular, detecting folded offsets.
    grid = np.linspace(x[0],x[-1],int(math.ceil(10*x[-1]))+1)
    depth, rise = section(grid)
    return section, grid, depth, 1/np.hypot(1.,rise)


def _position(segment, depth, inward):
    import numpy as np
    section, x, z, nz = _spline(segment)
    residual = z+inward*nz-depth
    crossings = np.flatnonzero((residual[:-1] <= 0) & (residual[1:] > 0))
    if len(crossings) != 1 or np.any((residual[:-1] > 0) & (residual[1:] <= 0)):
        return None
    i = crossings[0]
    lo, hi = x[i],x[i+1]
    for _ in range(34):
        mid = (lo+hi)/2
        y, slope = section(mid)
        if y + inward/math.hypot(1.,slope) < depth:
            lo = mid
        else:
            hi = mid
    return float(mid-inward*slope/math.hypot(1.,slope))


def temperature(segment, depth_km, inward_km, mode="steady"):
    """Return approximate in situ Celsius, or None for an unsupported point.

    depth_km is sea-level depth. inward_km is perpendicular to the local
    slab top, positive into the slab. Both model modes are fixed geological
    scenarios. The time-dependent solution is sampled at its final state.
    """
    if mode not in ("steady", "transient"):
        raise ValueError("expected steady or transient")
    if (segment not in BOOK["segments"] or not math.isfinite(depth_km)
            or not math.isfinite(inward_km) or depth_km < 0 or inward_km < 0):
        return None
    x = _position(segment, depth_km, inward_km)
    if x is None:
        return None
    theta = _sample(_mesh(segment,mode), x, depth_km)
    if theta is None:
        return None
    p = _config()[segment]
    top = p["ztrench"] * max(0.,1.-x/p["xcoast"])
    return theta + 0.3*(depth_km-top)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--verify", action="store_true", help="require cached files")
    args = parser.parse_args()
    for key in BOOK["files"]:
        read(key, fetch=not args.verify)
    for name, p in BOOK["segments"].items():
        if p["age_ma"] != _config()[name]["A*"]:
            raise ValueError("inconsistent plate age")
        ts = [temperature(name, p["arc_km"], 0., mode) for mode in ("steady","transient")]
        print(f"{name} at {p['arc_km']} km, slab top, steady {ts[0]:.1f} C, transient {ts[1]:.1f} C")


if __name__ == "__main__":
    main()
