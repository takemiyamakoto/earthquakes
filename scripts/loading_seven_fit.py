"""Can relationships learned on other earthquakes reproduce the seven cases?"""
from copy import copy

import numpy as np

if __package__:
    from . import loading_clusters as c, loading_seven_match as match
else:
    import loading_clusters as c, loading_seven_match as match


def features(x,p,rows,h):
    ids = p.ids
    position = c.mix.position(x.lat[ids],x.lon[ids],x.depth[ids],x.center[p.cell])
    base = np.column_stack([np.eye(len(p.weight))[p.cell],p.g.T,position,x.mw[ids]])
    orientation = np.column_stack([np.eye(4)[x.fault[ids]],x.dc[ids],x.span[ids]])

    def geometry(s):
        if not s:
            return [0.]*7
        down = s["down_dip_angles_deg"]
        t,p = np.cos(np.deg2rad(down))**2 if down else (0.,0.)
        return [1.,s["offset_km"],s["dip_deg"],min(s["angles_deg"]),float(bool(down)),t,p]

    slab = np.array([geometry(row["slab"]) for row in rows])
    # Symmetric summaries avoid identifying either receiver plane as the rupture.
    past = np.column_stack([v for a in (h.decade,h.year,h.far)
                            for v in (a.mean(axis=1),np.ptp(a,axis=1))])
    history = np.column_stack([np.arcsinh(past/10.),h.used,h.omitted])
    return {"base":base,"mechanism":np.column_stack([base,orientation]),
            "slab":np.column_stack([base,slab]),"history":np.column_stack([base,history]),
            "all":np.column_stack([base,orientation,slab,history])}


def fit(p,case,z,y,penalty):
    """Each annual block receives a fit excluding its year and every case."""
    out = np.full_like(y,np.nan,dtype=float)
    for year in np.unique(p.year):
        for half in (p.hit[:,0],~p.hit[:,0]):
            test = half&(p.year==year)
            if not test.any():
                continue
            train = half&~test&~case
            a,b = z[train],y[train]
            center,level = a.mean(axis=0),b.mean(axis=0)
            scale = np.linalg.norm(a-center,axis=0)
            # A column constant in training has zero slope, even if it
            # varies in the held year. Stabilize nearly constant columns.
            design = (z-center)/np.where(scale>1.e-10,scale,np.inf)
            u = design[train]
            beta = np.linalg.solve(u.T @ u+penalty*np.eye(u.shape[1]),u.T @ (b-level))
            out[test] = level+design[test] @ beta
    if not np.isfinite(out).all():
        raise ValueError("incomplete annual fits")
    return out


def evaluate(x,p,rows,h,case):
    y = np.column_stack([p.y[:,0],p.u[:,0].real])
    out = {}
    for key,z in features(x,p,rows,h).items():
        for penalty in ((1.,.25,4.) if key in ("base","all") else (1.,)):
            f = fit(p,case,z,y,penalty)
            q = copy(p)
            q.y,q.u = f[:,:1],f[:,1:2].astype(complex)
            full,rest = c.contrasts(c.means(q,np.stack([np.ones(len(case),bool),~case])))
            def rmse(g):
                return match.terms(np.sqrt(((y[g]-f[g])**2).mean(axis=0)))
            label = key if penalty==1. else f"{key}_{penalty:g}"
            out[label] = dict(rmse=rmse(~case),opposing_rmse=rmse(~case&~p.hit[:,0]),
                              case_mean=match.terms(f[case].mean(axis=0)),
                              contrast=match.terms(full),decrease=match.terms(full-rest))
    return out
