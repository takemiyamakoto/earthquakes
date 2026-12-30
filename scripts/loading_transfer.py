"""Static full-space strain and stress from prior Global CMT earthquakes.

No earthquake catalog data are exported. Positions are Earth-centered in
metres, moment in N m, displacement in m and tension-positive stress in Pa.
"""
import json
from datetime import date
from pathlib import Path

import numpy as np

if __package__:
    from . import loading_weather as weather
else:
    import loading_weather as weather

ROOT = Path(__file__).resolve().parents[1]
STUDY = ROOT / "research/loading"
RADIUS = 6371000.
MU = 30e9
NU = .25
EPOCH = date(1970, 1, 1)
JAN = {y: (date(y, 1, 1)-EPOCH).days for y in range(1976, 2027)}
VARIANTS = ("static", "pressure", "three_radii", "relax", "week", "since_1976")


def frame(lat, lon):
    """Up, south and east unit vectors in Earth-centered coordinates."""
    p, l = np.radians(lat), np.radians(lon)
    c, s, x, y = np.cos(p), np.sin(p), np.cos(l), np.sin(l)
    return (np.stack([c*x, c*y, s], axis=-1), np.stack([s*x, s*y, -c], axis=-1),
            np.stack([-y, x, np.zeros_like(p)], axis=-1))


def axes(lat, lon, angles):
    u, s, e = frame(lat, lon)

    def axis(plunge, azimuth):
        p, a = np.radians(plunge)[:, None], np.radians(azimuth)[:, None]
        return -np.sin(p)*u + np.cos(p)*(np.sin(a)*e-np.cos(a)*s)

    t, p = axis(*angles[:, :2].T), axis(*angles[:, 2:].T)
    if np.any(np.abs((t*p).sum(axis=1)) > .05):
        raise ValueError("invalid T/P axes")
    planes = np.stack([t+p, t-p], axis=1)
    return u, t, p, planes/np.linalg.norm(planes, axis=2, keepdims=True)


def parse_ndk(raw):
    """Mirror the time and axes of research/loading/src/catalog.rs."""
    lines = raw.splitlines()
    if len(lines) % 5:
        raise ValueError("incomplete NDK file")
    for i in range(0, len(lines), 5):
        ref, _, cen, tensor, axes_line = lines[i:i+5]
        day = date.fromisoformat(ref[5:15].decode().replace("/", "-"))
        h, m, s = map(float, ref[16:26].split(b":"))
        time = (day-EPOCH).days + (h*3600 + m*60 + s + float(cen[10:18]))/86400.
        if not JAN[1976] <= time < JAN[2026]:
            continue
        moment = float(axes_line[48:56])*10.**(int(tensor[:2])-7)
        mw = (2./3.)*(np.log10(moment)-9.1)
        if mw >= 5.5:
            yield (time, float(cen[22:29]), float(cen[34:42]), float(cen[48:53]),
                   moment, mw, float(axes_line[11:14]), float(axes_line[14:18]),
                   float(axes_line[41:44]), float(axes_line[44:48]))


def archive():
    first = json.loads((ROOT/"data/sources.json").read_text())["gcmt"]["files"]
    later = json.loads((STUDY/"gcmt.json").read_text())["outputs"]
    rows = []
    for path, meta in ((ROOT/".cache/sources/gcmt/jan76_dec20.ndk", first),
                       (ROOT/".cache/loading/later.ndk", later)):
        weather.check_file(path, meta[path.name])
        rows.extend(parse_ndk(path.read_bytes()))
    return Catalog(np.array(sorted(rows, key=lambda v: v[0])))


def outer(x, y):
    return x[..., :, None]*y[..., None, :]


def source_radius(moment):
    """Circular crack assumption with 4 MPa stress drop, in metres."""
    return np.cbrt(7*moment/(16*4e6))


def elastic(moment, dx):
    """Kelvin Green tensor differentiated for a trace-free moment tensor.

    dx points from each source to its receiver. Exclude the unresolved
    core before calling. sigma = 2 mu epsilon + lambda trace(epsilon) I.
    """
    r = np.linalg.norm(dx, axis=-1)
    if np.any(r <= 0):
        raise ValueError("point source singularity")
    n = dx / r[..., None]
    h = (moment @ n[..., None])[..., 0]
    q = np.sum(h*n, axis=-1)
    u = ((2-4*NU)*h+3*q[..., None]*n)/(16*np.pi*MU*(1-NU)*r[..., None]**2)
    stress = ((2-4*NU)*moment + 6*NU*(outer(h, n)+outer(n, h))
              + q[..., None, None]*((3-6*NU)*np.eye(3)-15*outer(n, n)))
    return u, stress/(8*np.pi*(1-NU)*r[..., None, None]**3)


def strain(stress):
    trace = np.trace(stress, axis1=-2, axis2=-1)[..., None, None]
    return (stress - NU/(1+NU)*trace*np.eye(3))/(2*MU)


def resolve(stress, planes, pressure=0.):
    """Average both nodal planes. Tension and slip-directed shear promote slip."""
    tractions = planes @ stress @ planes.T
    normal = np.trace(tractions, axis1=-2, axis2=-1)/2
    return tractions[..., 0, 1]+.6*(normal-pressure*np.trace(stress, axis1=-2, axis2=-1)/3)


def key(year, lat, lon, depth, mw):
    return int(year), lat, lon, depth, round(float(mw), 7)


class Catalog:
    def __init__(self, values):
        if not np.isfinite(values).all() or np.any(np.diff(values[:, 0]) < 0):
            raise ValueError("unordered or nonfinite sources")
        self.time, self.lat, self.lon, self.depth, self.m0, self.mw = values[:, :6].T
        self.year = 1976 + np.searchsorted(list(JAN.values()), self.time, side="right")-1
        up, t, p, self.planes = axes(self.lat, self.lon, values[:, 6:])
        self.pos = up*(RADIUS-1000*self.depth[:, None])
        self.moment = (outer(t, t)-outer(p, p))*self.m0[:, None, None]
        self.radius = source_radius(self.m0)
        self.lookup = {}
        for i, row in enumerate(zip(self.year, self.lat, self.lon, self.depth, self.mw)):
            k = key(*row)
            self.lookup[k] = None if k in self.lookup else i

    def match(self, row):
        k = key(*(row[k] for k in ("year", "lat", "lon", "depth", "mw")))
        i = self.lookup.get(k)
        if i is None:
            raise ValueError(f"ambiguous or missing centroid {k}")
        return i

    def nearby(self, pos, stop):
        # Broad latitude-independent 3D cube, then exact chord distance.
        top = self.time.searchsorted(stop)
        x = self.pos[:top, 0]
        index = np.flatnonzero(np.abs(x-pos[0]) <= 500000.)
        r = np.linalg.norm(pos-self.pos[index], axis=1)
        keep = r <= 500000.
        return index[keep], r[keep]

    def history(self, i, fixed=False):
        """Before Jan 1 or a seven-day lag. No future event enters either.

        For a separate fixed-receiver diagnostic, sample the same locations
        and mechanisms every January. Only this diagnostic uses later years.
        """
        year = int(self.year[i])
        stop, recent = JAN[year], self.time[i]-7.
        idx, distance = self.nearby(self.pos[i], JAN[2025] if fixed else max(recent, stop))
        near = distance < np.maximum(20000., 2*self.radius[idx])
        prior = (self.time[idx] >= JAN[year-10]) & (self.time[idx] < stop)
        counts = (int((prior & ~near).sum()), int((prior & near).sum()),
                  int((prior & near & (self.mw[idx] >= 7)).sum()))
        retained = idx[~near]
        _, stress = elastic(self.moment[retained], self.pos[i]-self.pos[retained])
        t = self.time[retained]
        planes = self.planes[i]
        cfs = resolve(stress, planes)
        decade = prior[~near]
        # A shifted ten-calendar-year window can start before 1976 in
        # the first week of 1986. Flag such a row rather than backfill.
        start = recent-(JAN[year]-JAN[year-10])
        week = cfs[(t >= start) & (t < recent)].sum() if start >= JAN[1976] else np.nan
        far = distance[~near] >= np.maximum(20000., 3*self.radius[retained])
        totals = [cfs[decade].sum(), resolve(stress[decade], planes, .5).sum(),
                  cfs[decade & far].sum(),
                  cfs[decade] @ np.exp((t[decade]-stop)/(365.25*3)),
                  week, cfs[t < stop].sum()]
        # Tensorial shear strain in the target's slip direction, dimensionless.
        e = strain(stress[decade].sum(axis=0))
        shear = planes[0] @ e @ planes[1]
        series = None
        if fixed:
            series = np.array([cfs[(t >= JAN[y-10]) & (t < JAN[y])].sum()
                               for y in range(1986, 2026)])
        return totals, shear, counts, series
