"""Finite-source sensitivity using cutde's Nikkhoo & Walter half-space solution."""
from datetime import date, timedelta

import numpy as np
from cutde import geometry, halfspace

if __package__:
    from . import loading_transfer as tr
else:
    import loading_transfer as tr


def local(cat, idx):
    up, south, east = tr.frame(cat.lat[idx], cat.lon[idx])
    return np.stack([east, -south, up], axis=1)


def project(frame, up, depth):
    """Source-centered azimuthal equidistant projection. Flat free surface."""
    ray = (frame @ up[..., None])[..., 0]
    s = np.linalg.norm(ray[:, :2], axis=1)
    angle = np.arctan2(s, ray[:, 2])
    ray[:, :2] *= (tr.RADIUS*angle/np.maximum(s, 1e-15))[:, None]
    ray[:, 2] = -1000*depth
    return ray


def rectangles(cat, idx, side, aspect=2., scale=1.):
    """Uniform shear with the catalog double couple. Each triangle accounts
    for half the moment. Reversing both slip and normal preserves its sign.
    """
    axes = local(cat, idx)
    planes = cat.planes[idx] @ axes.transpose(0, 2, 1)
    n, slip = planes[:, side], planes[:, 1-side]
    strike = np.cross([0., 0., 1.], n)
    sine = np.linalg.norm(strike, axis=1)
    strike[sine < 1e-10] = [0., 1., 0.]
    strike /= np.linalg.norm(strike, axis=1)[:, None]
    dip = np.cross(n, strike)
    area = np.pi*(cat.radius[idx]*scale)**2
    z = cat.depth[idx]*1000
    if np.any(z <= 0):
        raise ValueError("finite source requires positive depth")
    width = np.minimum(np.sqrt(area/aspect), 1.98*z/np.maximum(sine, 1e-10))
    length = area/width
    a, b = strike*(length/2)[:, None], dip*(width/2)[:, None]
    vertices = np.stack([-a-b, a-b, a+b, b-a], axis=1)
    vertices[:, :, 2] -= z[:, None]
    triangles = vertices[:, [[0, 1, 2], [0, 2, 3]]].reshape(-1, 3, 3)
    rotations = geometry.compute_efcs_to_tdcs_rotations(triangles)
    u = slip*(cat.m0[idx]/(area*tr.MU))[:, None]
    slips = (rotations @ u.repeat(2, axis=0)[:, :, None])[:, :, 0]
    slips[:, 2] = 0.
    return axes, triangles, slips


def finite_cfs(cat, source, receiver, side):
    axes, triangles, slips = rectangles(cat, source, side)
    up = tr.frame(cat.lat[receiver], cat.lon[receiver])[0]
    x = project(axes, up, cat.depth[receiver])
    strain = halfspace.strain(x.repeat(2, axis=0), triangles, slips, tr.NU)
    stress = geometry.strain_to_stress(strain.reshape(-1, 2, 6).sum(axis=1), tr.MU, tr.NU)
    sigma = stress[:, [[0, 3, 4], [3, 1, 5], [4, 5, 2]]]
    # Parallel-transport the receiver's local tangent frame along the arc
    # to the source before resolving traction in the flat half-space.
    n = cat.planes[receiver] @ axes.transpose(0, 2, 1)
    u = (axes @ up[:, :, None])[:, :, 0]
    tilt = u + [0., 0., 1.]
    tangent = n - np.sum(n*u[:, None, :], axis=2, keepdims=True)*u[:, None, :]
    along = np.sum(tangent*tilt[:, None, :], axis=2)/(1+u[:, 2, None])
    shifted = tangent - along[:, :, None]*tilt[:, None, :]
    shifted[:, :, 2] = (n*u[:, None, :]).sum(axis=2)
    tractions = shifted @ sigma @ shifted.transpose(0, 2, 1)
    out = tractions[:, 0, 1]+.3*np.trace(tractions, axis1=1, axis2=2)
    if not np.isfinite(out).all():
        raise ValueError("singular finite-source result")
    return out


def finite_history(cat, targets):
    """Repeat identical 10-year windows, with and without near sources."""
    out = np.zeros((len(targets), 3))
    for lo in range(0, len(targets), 400):
        links = []
        for k in range(lo, min(lo+400, len(targets))):
            i = targets[k]
            year = int(cat.year[i])
            idx, r = cat.nearby(cat.pos[i], tr.JAN[year])
            # Identical reported centroids put the receiver on the shared
            # triangle edge. Their side of the rupture is unresolved.
            valid = (cat.time[idx] >= tr.JAN[year-10]) & (r >= 1.)
            far = r >= np.maximum(20000., 2*cat.radius[idx])
            links.extend((k, j, f) for j, f in zip(idx[valid], far[valid]))
        if not links:
            continue
        row, source, far = np.array(links, dtype=int).T
        a, b = (finite_cfs(cat, source, targets[row], j) for j in range(2))
        # Catalog plane indices are arbitrary. Report shallow vs steep.
        shallow = np.abs((cat.planes[source] @ local(cat, source)[:, 2, :, None])[:, :, 0])
        first = shallow[:, 0] >= shallow[:, 1]
        np.add.at(out, row, np.column_stack([np.where(first, a, b), np.where(first, b, a),
                                             .5*(a+b)*far]))
    return out


def vertical(cat, row):
    """Check relative uplift across the Wusi–Sabine seafloor instruments."""
    start, stop = [(date.fromisoformat(row[k])-tr.EPOCH).days for k in ("start", "end_approx")]
    sites = np.array([row["position"], row["reference_position"]])
    up = tr.frame(*sites.T)[0]
    idx = np.flatnonzero((cat.time >= start) & (cat.time < stop))
    r = np.linalg.norm(cat.pos[idx, None, :]-tr.RADIUS*up[None, :, :], axis=2)
    keep = r.max(axis=1) <= 500000.
    idx, r = idx[keep], r[keep]
    match = [k for k, j in enumerate(idx)
             if (tr.EPOCH+timedelta(days=float(cat.time[j]))).isoformat() == row["day"]
             and [cat.lat[j], cat.lon[j]] == row["centroid"]]
    if len(match) != 1:
        raise ValueError("missing or ambiguous recorded seafloor step")
    k, = match
    src = idx[k]
    estimates = []
    for side in (0, 1):
        axes, triangles, slips = rectangles(cat, idx, side)
        motions = []
        for site in up:
            x = project(axes, site, 0.)
            u = halfspace.disp(x.repeat(2, axis=0), triangles, slips, tr.NU)
            motions.append(u[:, 2].reshape(-1, 2).sum(axis=1)*1000.)
        diff = motions[0]-motions[1]
        estimates.append({"step_mm": diff[k], "other_steps_mm": diff.sum()-diff[k]})
    years = (stop-start)/365.25
    return {"source_mw": cat.mw[src], "site_distances_km": (r[k]/1000).tolist(),
            "point_exclusion_km": max(20., 2*cat.radius[src]/1000),
            "events_in_interval": len(idx), "source_planes": estimates,
            "observed_step_mm": row["step_mm"], "observed_rate_mm_yr": row["rate_mm_yr"],
            "years_approx": years, "trend_displacement_mm": row["rate_mm_yr"]*years,
            "trend_uncertainty_mm": row["uncertainty_mm_yr"]*years}


def offset(cat, row):
    """Compare an observed surface vector with both source-plane solutions."""
    day = (date.fromisoformat(row["day"])-tr.EPOCH).days
    lat, lon = row["centroid"]
    idx = np.flatnonzero((cat.time >= day) & (cat.time < day+1)
                         & (cat.lat == lat) & (cat.lon == lon))
    if len(idx) != 1:
        raise ValueError(f"unmatched campaign offset {row['site']}")
    up, south, east = tr.frame(*row["position"])
    estimates = []
    for j in (0, 1):
        axes, triangles, slips = rectangles(cat, idx, j)
        x = project(axes, up, 0.)
        u = halfspace.disp(x.repeat(2, axis=0), triangles, slips, tr.NU).sum(axis=0)
        # Transport horizontal vectors from the source frame to the station.
        n = axes[0, 2]
        h = u[:2] @ axes[0, :2]
        h -= (h @ up)/(1+n @ up)*(n+up)
        estimates.append((1000*np.array([h @ east, -h @ south, u[2]])).tolist())
    return {"site": row["site"], "day": row["day"], "source": row["source"],
            "observed_mm": row["east_north_up_mm"], "modeled_mm": estimates}
