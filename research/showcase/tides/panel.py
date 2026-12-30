"""Reproduce the historical panel. Only derived summaries leave the cache."""
from datetime import date
from hashlib import sha256
import json
import os
from pathlib import Path
import sys
from types import SimpleNamespace

import numpy as np
from scipy.spatial import cKDTree

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
STORE = ROOT / ".cache/showcase/v1/tides"
if os.environ.get("TIDES_SCRATCH"):
    path = Path(os.environ["TIDES_SCRATCH"]).resolve()
    if path.parent != STORE:
        raise ValueError("use a staging directory under .cache/showcase/v1/tides")
    STORE = path
    OUTPUT = STORE
else:
    OUTPUT = HERE
CACHE = ROOT / ".cache/loading"
PREVIOUS = ROOT / "research/loading"
sys.path.insert(0, str(ROOT))

from scripts import loading_downdip as dd, loading_east_network as en
from scripts import loading_magnitude_pairs as pairs

ERA = ("1990–99", "2000–13", "2014–25")
REGIME = ("reinforcing", "opposing")
MARGINS = (0, 5, 10, 15)
FREQUENCIES = (0, -.137, .137)
DRAWS = 1999


def dump(path, obj):
    def convert(x):
        if isinstance(x, np.ndarray):
            return x.tolist()
        if isinstance(x, np.generic):
            return x.item()
        raise TypeError(type(x))
    path.write_text(json.dumps(obj, indent=2, sort_keys=True, allow_nan=False,
                               default=convert, ensure_ascii=False) + "\n")


def digest(path):
    return sha256(path.read_bytes()).hexdigest()


def manifest():
    if digest(HERE / "PLAN.md") != (HERE / "PLAN.sha256").read_text().split()[0]:
        raise ValueError("analysis plan changed")
    paths = [
        HERE / "PLAN.md", ROOT / "data/sources.json", ROOT / "research/sky/src/ephem.rs",
        ROOT / ".cache/sources/gcmt/jan76_dec20.ndk", CACHE / "later.ndk", CACHE / "coast.bin",
        *[PREVIOUS / (k + ".json") for k in ("coast", "gcmt", "crust", "bathy", "ocean")],
        *[PREVIOUS / (k + "-results.json") for k in
          ("beats", "opposition", "m4", "seven", "east", "downdip")],
        *[CACHE / (k + ".json") for k in
          ("opposition", "stress-rate", "magnitude", "clusters", "downdip")],
    ]
    return {"files": {str(p.relative_to(ROOT)): digest(p) for p in paths},
            "comcat_prefix_rows_and_sha256": dd.m.com.INPUTS,
            "versions": {"numpy": np.__version__, "scipy": __import__("scipy").__version__},
            "end_exclusive": "2026-01-01", "purpose": "conditional historical timing only"}


def load():
    with np.load(STORE / "panel.npz", allow_pickle=False) as z:
        return SimpleNamespace(**dict(z))


def day(t):
    return str(np.datetime64(int(t), "D"))


def clock(t):
    """Port of loading::elastic::phases and sky::ephem over 1990–2025."""
    t = np.asarray(t)
    if np.any((t < dd.m.com.START) | (t >= dd.m.com.END)):
        raise ValueError("outside 1990–2025")
    dt = np.interp(1970 + t/365.2425, np.arange(1985, 2031, 5),
                   [54.3, 56.9, 60.8, 63.8, 64.7, 66.1, 67.6, 69.4, 69.1, 69.2])
    c = (t + dt/86400. - 10957.5)/36525.
    elong = (297.8501921 + c*(445267.1114034 + c*(-.0018819 + c*(1/545868 - c/113065000)))) % 360
    node = np.deg2rad((125.0445479 + c*(-1934.1362891 + c*(.0020754 + c*(1/467441 - c/60616000)))) % 360)
    g = 360 * (t % 1.)
    m2 = (1 - .037*np.cos(node))*np.exp(1j*np.deg2rad(2*(g-elong)-2.1*np.sin(node)))
    return np.stack([m2, np.exp(2j*np.deg2rad(g))], axis=-1)


def month_grid(t):
    """Each three-hour congruence class occurs once, first slot is the event."""
    months = np.floor(t).astype("datetime64[D]").astype("datetime64[M]")
    start = months.astype("datetime64[D]").astype(int)
    days = (months + 1).astype("datetime64[D]").astype(int) - start
    index = np.arange(31 * 8)
    trial = start[:, None] + ((t-start)[:, None] + index/8) % days[:, None]
    trial[:, 0] = t
    return trial, days, (index < 8*days[:, None]) & (trial >= dd.m.com.START + 7)


def links(x, catalog, limit, km, dz=None):
    """Map nearby time series onto the monthly controls via short sorted slices."""
    sites = pairs.frame(x.lat, x.lon)[:, 0]
    sources = pairs.frame(*catalog[:, 1:3].T)[:, 0]
    hits = np.zeros_like(x.trial, bool)
    activity = np.zeros(len(x.time), int)
    for i, (t, slots) in enumerate(zip(x.time, x.trial, strict=True)):
        a, b = np.searchsorted(catalog[:, 0], [slots.min()-91, slots.max()])
        take = np.flatnonzero((sources[a:b] @ sites[i]) >= np.cos(km/6371.)) + a
        if dz is not None:
            take = take[abs(catalog[take, 3] - x.depth[i]) <= dz]
        times = catalog[take, 0]
        # Condition on the rest of the catalog. Exclude this centroid from
        # its own hypothetical history when moving it later in its month.
        times = times[abs(times - t) > 1.e-8]
        hits[i] = np.searchsorted(times, slots-7) < np.searchsorted(times, slots-limit)
        activity[i] = ((times >= t-91) & (times < t-7)).sum()
    return hits, activity


def network(x):
    """Join body and surface station counts in the two pinned CMT archives."""
    first = json.loads((ROOT / 'data/sources.json').read_text())['gcmt']['files']
    later = json.loads((PREVIOUS / 'gcmt.json').read_text())['outputs']
    def key(t, y, u, z):
        return round(t*86400., 1), y, u, z
    keys = {key(*v): i for i, v in enumerate(zip(x.time, x.lat, x.lon, x.depth, strict=True))}
    out = np.full((len(x.time), 3), np.nan)
    for path, meta in ((ROOT / '.cache/sources/gcmt/jan76_dec20.ndk', first),
                       (CACHE / 'later.ndk', later)):
        en.tr.weather.check_file(path, meta[path.name])
        rows = path.read_bytes().splitlines()
        for ref, info, cen in zip(rows[::5], rows[1::5], rows[2::5], strict=True):
            if not b"1990" <= ref[5:9] <= b"2025":
                continue
            d = date.fromisoformat(ref[5:15].decode().replace("/", "-")) - en.tr.EPOCH
            h, m, s = map(float, ref[16:26].split(b":"))
            t = d.days + (3600*h+60*m+s+float(cen[10:18]))/86400.
            j = keys.get(key(t, float(cen[22:29]), float(cen[34:42]), float(cen[48:53])))
            if j is not None:
                if np.isfinite(out[j]).any():
                    raise ValueError("ambiguous network join")
                out[j] = en.ndk_fields(info, cen)
    if not np.isfinite(out).all():
        raise ValueError(f"missing network counts for {(~np.isfinite(out[:,0])).sum()}")
    return out


def coast_km(lat, lon):
    """Nearest short coastal arc on a sphere, including across the date line."""
    path = CACHE / 'coast.bin'
    en.tr.weather.check_file(path, json.loads((PREVIOUS / "coast.json").read_text())["outputs"][path.name])
    segments = np.fromfile(path, dtype="<i4").reshape(-1, 2, 2)/1.e7

    def xyz(lat, lon):
        y, z = map(np.deg2rad, (lat, lon))
        return np.stack([np.cos(y)*np.cos(z), np.cos(y)*np.sin(z), np.sin(y)], axis=-1)
    a, b = xyz(segments[:, :, 1], segments[:, :, 0]).transpose(1, 0, 2)
    span = np.linalg.norm(a-b, axis=1).max()
    tree = cKDTree(a)
    v = xyz(lat, lon)
    dist, _ = tree.query(v)
    # A closer arc's first vertex must fall within this chord bound.
    out = 2*np.arcsin(dist/2)
    for i, ids in enumerate(tree.query_ball_point(v, dist+span)):
        u, w = a[ids], b[ids]
        out[i] = min(out[i], 2*np.arcsin(np.linalg.norm(w-v[i], axis=1).min()/2))
        n = np.cross(u, w)
        length = np.linalg.norm(n, axis=1)
        interior = ((np.cross(u, v[i])*n).sum(1) > 0) & ((np.cross(v[i], w)*n).sum(1) > 0)
        if interior.any():
            out[i] = min(out[i], np.arcsin(np.clip(abs(n[interior] @ v[i])/length[interior], 0., 1.)).min())
    return out*6371.


def build():
    main = manifest()
    STORE.mkdir(parents=True, exist_ok=True)
    d = dd.read()
    rows = json.loads(dd.SOURCE.read_text())["targets"]
    source, cat = dd.c.read()
    p = dd.c.mag.sr.panel(source, (source.mw >= 5.) & source.quiet & (source.time >= dd.m.com.START + 7))
    keep = d.original | d.external
    x = SimpleNamespace(**{k: getattr(d, k)[keep] for k in (
        "lat", "lon", "depth", "mw", "year", "time", "t", "p", "slab", "fault",
        "era", "original", "external", "opp", "pa", "cos")})
    z = x.original
    x.response, x.shear = (dd.c.op.m2.complex_pair([rows[i][name] for i in np.flatnonzero(keep)])
                           for name in ("response", "shear"))
    x.cross = np.zeros((len(x.time), 2, 2), complex)
    x.cross[z] = source.transverse[p.ids, :, :2]
    if not (z.sum() == 272 and x.external.sum() == 1630
            and np.allclose(x.time[z], source.time[p.ids], rtol=0., atol=1.e-8)
            and np.allclose(x.response[z], source.cfs[p.ids, :2], rtol=0., atol=1.e-7)
            and np.allclose(d.phases[d.original], p.u.real, rtol=0., atol=1.e-9)
            and np.array_equal(d.oppositions[d.original], ~p.hit)
            and np.allclose(d.excess[d.original], p.y, rtol=0., atol=1.e-7)):
        raise ValueError("original 272 × 127 replay changed")
    x.center, x.weight = source.center, source.weight
    x.cell = np.full(len(x.time), -1)
    x.cell[z] = p.cell
    x.region = np.full(len(x.time), -1)
    x.region[z] = p.region
    x.trial, x.days, x.ok = month_grid(x.time)
    x.clock = clock(x.trial)
    ref = np.array([rows[i]["times"][0] for i in np.flatnonzero(keep)])
    ref = dd.c.op.m2.complex_pair(ref.reshape(len(x.time), 2, 2))
    error = abs(x.clock[:, 0] - ref).max()
    if error > 1.e-9:
        raise ValueError(f"ephemeris disagreement {error}")
    x.up = pairs.frame(x.lat, x.lon)[:, 0]
    pos = np.searchsorted(cat[:, 0], x.time)
    if not np.allclose(cat[pos, 0], x.time, rtol=0, atol=1.e-8):
        raise ValueError("sequence join changed")
    x.family = dd.c.links.links(cat, pos).families["month"]
    bad, x.large_count = links(x, cat[cat[:, 4] >= 5.5], 0., 200.)
    x.ok &= ~bad
    com = dd.m.com.catalog()
    edges = dd.m.windows.edges(com, np.column_stack([x.time, x.lat, x.lon, x.depth]))
    flags = dd.m.windows.masks(edges)
    small = com[(com[:, 4] >= 4.) & (com[:, 4] < 4.75)]
    x.neighbor, x.activity = links(x, small, 10/1440., 50., 25.)
    x.small = x.neighbor[:, 0]
    if not (np.array_equal(x.small, flags["small"]) and x.ok[:, 0].all()):
        raise ValueError("neighbor windows or exclusion changed")
    x.cases = (x.era == 2) & x.opp & x.small
    x.local = np.isin(x.cell, [8, 10])
    x.north, x.south = x.cell == 10, x.cell == 8
    if (not np.array_equal(flags["literal"][x.cases], x.small[x.cases])
            or (x.cases & x.external).sum() != 27 or (x.cases & z).sum() != 7
            or x.local.sum() != 80 or (x.local & x.cases).sum() != 5 or x.small[z].sum() != 23):
        raise ValueError("historical replication counts changed")
    x.net = network(x)
    x.coast = coast_km(x.lat, x.lon)
    np.savez(STORE / "panel.npz", **vars(x))
    print("Replayed 272, 80, 7, 5 and 27. Max complex clock discrepancy", error)
    dump(OUTPUT / "results/inputs.json", main)


if __name__ == "__main__":
    build()
