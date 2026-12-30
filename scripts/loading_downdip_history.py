"""Antecedent static stress on the expanded deep Global CMT receivers.

Use the same independent Mw >= 5.5 source archive and the same static
step calculation as the seven cases. No tidal response, geographic screen
or information on the preceding M4 neighbors enters this calculation.
"""
from types import SimpleNamespace

import numpy as np

if __package__:
    from . import loading_seven_history as history, loading_transfer as tr
else:
    import loading_seven_history as history, loading_transfer as tr


def receivers(x):
    """Position in metres and signed plane normals in Earth-centered axes."""
    time, lat, lon, depth, mw, planes = (np.asarray(a, dtype=float) for a in
                                         (x.time, x.lat, x.lon, x.depth, x.mw, x.planes))
    if (time.ndim != 1 or not time.size or planes.shape != (time.size, 2, 3)
            or not np.isfinite(planes).all()
            or any(a.shape != time.shape or not np.isfinite(a).all()
                   for a in (time, lat, lon, depth, mw))):
        raise ValueError("expected aligned, finite receiver data")
    if (time[0] < tr.JAN[1990]+7 or time[-1] >= tr.JAN[2026] or (np.diff(time) < 0.).any()
            or (abs(lat) > 90.).any() or (abs(lon) > 180.).any() or (mw < 5.).any()
            or (depth <= 70.).any() or (depth > 150.).any()):
        raise ValueError("unexpected receiver sample or time order")
    if (not np.allclose(planes @ planes.transpose(0, 2, 1), np.eye(2), rtol=0., atol=1.e-8)
            or (abs(planes[:, 0, 0])+1.e-8 < abs(planes[:, 1, 0])).any()):
        raise ValueError("expected orthogonal signed unit planes in increasing dip order")
    frame = np.stack(tr.frame(lat, lon), axis=1)
    return frame[:, 0]*(tr.RADIUS-1000.*depth[:, None]), planes @ frame


def calculate(x):
    """One row per target in panel order, paired stresses in kPa.

    Decade and year end immediately before the centroid. Far uses the
    wider three-radius exclusion for the decade. A sum with zero sources
    is zero by construction. Peak and recency are undefined for that row.
    """
    positions, normals = receivers(x)
    cat = tr.archive()
    rows = [history.prior(cat, t, pos, planes)
            for t, pos, planes in zip(x.time, positions, normals, strict=True)]
    return SimpleNamespace(**{k: np.array([r[k] for r in rows]) for k in rows[0]})
