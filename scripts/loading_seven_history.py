"""Prior static Coulomb steps on both candidate planes of the deep targets.

Source moments and positions come from the pinned Mw >= 5.5 archive. Receivers
can be smaller. These sums omit unresolved cores and have no tectonic loading,
relaxation or initial stress term. They do not assign mechanisms to M4 origins.
"""
import json
from types import SimpleNamespace

import numpy as np

if __package__:
    from . import loading_magnitude as mag, loading_transfer as tr
else:
    import loading_magnitude as mag, loading_transfer as tr

YEAR = 365.25
# Independent parses of the NDK timestamps can differ by a few floating-point
# steps. Exclude coincident centroids within 0.864 ms (well below NDK precision).
TIME_EPS = 1.e-8


def resolve_kpa(stress, planes):
    """Positive slip-directed shear and tension favor slip on each plane."""
    traction = planes @ stress @ planes.T
    normal = np.diagonal(traction, axis1=-2, axis2=-1)
    return (traction[..., 0, 1, None] + .6*normal)/1000.


def sources(cat, time, pos):
    """The trailing decade just before centroid time, in UTC days."""
    start = time - 10*YEAR
    if start < tr.JAN[1976] or time >= tr.JAN[2026]:
        raise ValueError("incomplete stress history")
    idx, distance = cat.nearby(pos, time-TIME_EPS)
    prior_decade = cat.time[idx] >= start
    return idx[prior_decade], distance[prior_decade]


def prior(cat, time, pos, planes):
    """Trailing windows ending just before centroid time, in UTC days."""
    idx, distance = sources(cat, time, pos)
    lag = time - cat.time[idx]
    recent = lag <= YEAR
    core = distance < np.maximum(20_000., 2*cat.radius[idx])
    use = idx[~core]
    far = distance[~core] >= np.maximum(20_000., 3*cat.radius[use])
    _, stress = tr.elastic(cat.moment[use], pos-cat.pos[use])
    steps = resolve_kpa(stress, planes)
    avg = steps.mean(axis=1)
    peak = np.argmax(np.abs(avg)) if len(use) else None
    return dict(decade=steps.sum(axis=0), year=steps[recent[~core]].sum(axis=0),
                far=steps[far].sum(axis=0), used=len(use), omitted=core.sum(),
                omitted_large=(core & (cat.mw[idx] >= 7.)).sum(),
                year_used=(recent & ~core).sum(), year_omitted=(recent & core).sum(),
                far_used=far.sum(), peak=avg[peak] if len(use) else np.nan,
                peak_days=lag[~core][peak] if len(use) else np.nan,
                recent_days=lag[~core][-1] if len(use) else np.nan)


def receivers(x, ids):
    """Convert the local up, south, east mechanism to Earth-centered axes."""
    rows = json.loads(mag.SOURCE.read_text())["targets"]
    planes = np.array([rows[i]["planes"] for i in ids])
    dc, span = mag.mix.orientation(planes)
    if (not np.allclose([rows[i]["time"] for i in ids], x.time[ids], atol=TIME_EPS, rtol=0.)
            or not np.allclose(dc, x.dc[ids], atol=1.e-8, rtol=0.)
            or not np.allclose(span, x.span[ids], atol=1.e-8, rtol=0.)
            or np.any(abs(planes[:, 0, 0])+1.e-8 < abs(planes[:, 1, 0]))):
        raise ValueError("wrong receiver order or orientation")
    frame = np.stack(tr.frame(x.lat[ids], x.lon[ids]), axis=1)
    pos = frame[:, 0]*(tr.RADIUS - 1000*x.depth[ids, None])
    return pos, planes @ frame


def calculate(x, p):
    """Arrays follow p.ids. Each stress pair is shallower then steeper, in kPa."""
    pos, normals = receivers(x, p.ids)
    cat = tr.archive()
    histories = [prior(cat, *v) for v in zip(x.time[p.ids], pos, normals)]
    return SimpleNamespace(**{k: np.array([h[k] for h in histories]) for k in histories[0]})


def finite_sums(cat, x, ids, pos, normals, include_core):
    """Sum finite half-space solutions for shallower and steeper sources."""
    if __package__:
        from . import loading_rupture as rupture
    else:
        import loading_rupture as rupture

    links = []
    for k, (time, origin) in enumerate(zip(x.time[ids], pos)):
        idx, distance = sources(cat, time, origin)
        # A coincident receiver lies on the common triangle edge. Refuse
        # such a case instead of silently changing the contributing set.
        if include_core and np.any(distance < 1.):
            raise ValueError("unresolved coincident finite source")
        if not include_core:
            idx = idx[distance >= np.maximum(20_000., 2*cat.radius[idx])]
        links.extend((k, j) for j in idx)
    sums = np.zeros((len(ids), 2))
    if not links:
        return sums
    row, source = np.array(links, dtype=int).T
    # The existing finite solver indexes both ends of a link in one table.
    # Append only receiver geometry. Source indices remain in the archive.
    both = SimpleNamespace(lat=np.r_[cat.lat, x.lat[ids]], lon=np.r_[cat.lon, x.lon[ids]],
                           depth=np.r_[cat.depth, x.depth[ids]], planes=np.r_[cat.planes, normals],
                           m0=cat.m0, radius=cat.radius)
    target = len(cat.time)+row
    a, b = (rupture.finite_cfs(both, source, target, side)/1000. for side in (0, 1))
    up = rupture.local(cat, source)[:, 2, :, None]
    vertical = abs((cat.planes[source] @ up)[:, :, 0])
    first = vertical[:, 0] >= vertical[:, 1]
    np.add.at(sums, row, np.column_stack([np.where(first, a, b), np.where(first, b, a)]))
    return sums


def finite(x, p, case, *, include_core=True):
    """kPa, rows p.ids[case], columns source-plane choices, averaged receivers."""
    ids = p.ids[case]
    pos, normals = receivers(x, ids)
    return finite_sums(tr.archive(), x, ids, pos, normals, include_core)


def orientation_limit(dx, planes, mw):
    """Maximum absolute static step in Pa over all double couples.

    On trace-free tensors the functional is G:M. For unit orthogonal
    T, P its extrema are ±M0 times the spectral range of G. The trace
    part is irrelevant. Evaluate the five independent directions via a
    symmetric traceless projection of all nine elementary matrices.
    """
    moment = 10.**(1.5*mw+9.1)
    if np.linalg.norm(dx) < max(20000., 2*tr.source_radius(moment)):
        raise ValueError("small neighbor in unresolved core")
    basis = np.eye(9).reshape(9, 3, 3)
    basis = .5*(basis+basis.transpose(0, 2, 1))
    basis -= np.trace(basis, axis1=1, axis2=2)[:, None, None]*np.eye(3)/3.
    _, stress = tr.elastic(basis*moment, np.broadcast_to(dx, (9, 3)))
    g = (1000.*resolve_kpa(stress, planes)).T.reshape(2, 3, 3)
    return np.ptp(np.linalg.eigvalsh(g), axis=1)


def small_sources(x, ids, origins):
    """Check all magnitudes in the same two verified Global CMT archives."""
    from datetime import date

    pos, planes = receivers(x, ids)
    _, lat, lon, z, m = origins.T
    up = tr.frame(lat, lon)[0]
    dx = pos-up*(tr.RADIUS-1000*z[:, None])
    found = np.zeros(len(ids), int)
    for path in (tr.ROOT/".cache/sources/gcmt/jan76_dec20.ndk", tr.ROOT/".cache/loading/later.ndk"):
        lines = path.read_bytes().splitlines()
        for ref, cen in zip(lines[::5], lines[2::5], strict=True):
            day = (date.fromisoformat(ref[5:15].decode().replace("/", "-"))-tr.EPOCH).days
            if day < origins[:, 0].min()-1 or day > origins[:, 0].max()+1:
                continue
            h, minute, sec = map(float, ref[16:26].split(b":"))
            time = day+(3600*h+60*minute+sec+float(cen[10:18]))/86400.
            near = abs(time-origins[:, 0]) <= 120./86400.
            if near.any():
                center = tr.frame(float(cen[22:29]), float(cen[34:42]))[0]
                arc = tr.RADIUS*np.arccos(np.clip(up @ center, -1., 1.))
                found += near & (arc <= 100000.)
    return [dict(candidates=int(n), chord_km=np.linalg.norm(d)/1000.,
                 max_pa=orientation_limit(d, a, mag_value).tolist(),
                 higher_max_pa=orientation_limit(d, a, mag_value+.3).tolist())
            for n, d, a, mag_value in zip(found, dx, planes, m, strict=True)]
