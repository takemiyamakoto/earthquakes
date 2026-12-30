"""Exact deletions and comparisons with other late opposing earthquakes."""
from itertools import combinations, product
from math import comb

import numpy as np

if __package__:
    from . import loading_clusters as c, loading_magnitude_pairs as pairs
else:
    import loading_clusters as c, loading_magnitude_pairs as pairs

KEYS = ("pa","projection")


def terms(values):
    return dict(zip(KEYS,values,strict=True))


def contributions(p,case):
    """Decrease on removal, with weights rebuilt at every subset.

    For k of n-1 deletions preceding case j, each k has probability 1/n
    and each subset has conditional probability 1 / choose(n-1,k).
    """
    ids = np.flatnonzero(case)
    n = len(ids)
    powers = 1 << np.arange(n)
    bits = (np.arange(1<<n)[:,None] & powers)>0
    keep = np.ones((len(bits),len(case)),bool)
    keep[:,ids] = ~bits
    v = c.contrasts(c.means(p,keep))
    if not np.isfinite(v).all():
        raise ValueError("empty tidal half in deletion")
    weights = np.array([1./(n*comb(n-1,k)) for k in range(n)])
    share = []
    for j,power in enumerate(powers):
        subset = np.flatnonzero(~bits[:,j])
        share.append(weights[bits[subset].sum(axis=1)] @ (v[subset]-v[subset+power]))
    if not np.allclose(np.sum(share,axis=0),v[0]-v[-1],atol=1.e-10,rtol=0):
        raise ValueError("deletions do not sum")
    return [dict(single_drop=terms(a),contribution=terms(b))
            for a,b in zip(v[0]-v[powers],share,strict=True)]


def assignments(case,pool,strata):
    """Enumerate unordered case sets, including the observed one exactly once."""
    if not case.any() or (case&~pool).any():
        raise ValueError("expected nonempty subset of pool")
    levels = np.unique(strata[case])
    sets,counts = [],[]
    for g in levels:
        ids = np.flatnonzero(pool&(strata==g))
        n = int(case[ids].sum())
        counts.append((n,len(ids)))
        sets.append(list(combinations(ids,n)))
    # Combinations in each stratum have a fixed size, which may differ
    # across strata. Flatten tuples in a common order across assignments.
    chosen = np.array([sum(group,()) for group in product(*sets)])
    return chosen,counts


def reference(actual,v):
    return dict(observed=float(actual),expected=float(np.mean(v)),
                central_95=np.percentile(v,[2.5,97.5]).tolist(),
                at_least=int(np.sum(v>=actual-1.e-10)),at_most=int(np.sum(v<=actual+1.e-10)))


def exact(p,case,pool,strata,traits=None):
    chosen,counts = assignments(case,pool,strata)
    obs = np.flatnonzero(case[chosen].all(axis=1)).item()
    base = c.contrasts(c.means(p,np.ones(len(case))))[0]
    # Bound memory even with many alternative case assignments.
    def drop(batch):
        keep = np.ones((len(batch),len(case)),bool)
        keep[np.arange(len(batch))[:,None],batch] = False
        return base-c.contrasts(c.means(p,keep))
    differences = np.concatenate([drop(chosen[i:i+1000]) for i in range(0,len(chosen),1000)])
    if not np.isfinite(differences).all():
        raise ValueError("unsupported deletion")
    out = dict(assignments=len(chosen),movable_cases=sum(k for k,n in counts if n>k),
               eligible_controls=sum(n-k for k,n in counts),strata=counts)
    for j,key in enumerate(KEYS):
        out[key] = reference(differences[obs,j],differences[:,j])
    values = {"negative":(p.u[:,0].real<0).astype(int),"cosine":p.u[:,0].real,**(traits or {})}
    out["features"] = {}
    for key,value in values.items():
        a = value[chosen]
        # Compare known cases with the same number of measured alternatives.
        n = np.isfinite(a).sum(axis=1)
        ok = n==n[obs]
        if n[obs]:
            v = np.nansum(a,axis=1)
            if key!="negative":
                v = v/n[obs]
            out["features"][key] = dict(n=int(n[obs]),sets=int(ok.sum()),**reference(v[obs],v[ok]))
    return out


def similar(x,p,case,pool):
    """Same-cell opponents, using the magnitude study's signed match rule."""
    ids = p.ids
    basis = pairs.frame(x.lat[ids],x.lon[ids])
    dc = pairs.tensors(x.dc[ids])
    depth = x.depth[ids]
    matched = {}
    for k in np.unique(p.cell[case]):
        a = np.flatnonzero(case&(p.cell==k))
        b = np.flatnonzero(pool&~case&(p.cell==k))
        if not len(b):
            continue
        i,j = np.repeat(a,len(b)),np.tile(b,len(a))
        g = pairs.geometry(basis,depth,dc,i,j)
        for t in pairs.match(g,len(a),len(b)):
            h,z,s = g[t]
            matched[i[t]] = dict(horizontal_km=h,depth_gap_km=z,similarity=s,
                                 peer_cos=p.u[j[t],0].real,peer_pa=p.y[j[t],0])
    return matched


def controls(x,p,rows,h,case,pool,background):
    """Keep the number of selected earthquakes per cell and vary one extra control."""
    fault,depth = x.fault[p.ids],x.depth[p.ids]
    def slab(field):
        return np.array([field(r["slab"]) if r["slab"] else np.nan for r in rows],float)
    offset = slab(lambda s: s["offset_km"])
    angle = slab(lambda s: min(s["angles_deg"]))
    def axis(s):
        v = s["down_dip_angles_deg"]
        return np.nan if v is None else v[0]
    stress = h.decade.mean(axis=1)
    signs = np.sign(h.decade)
    stable = np.where(signs[:,0]==signs[:,1],signs[:,0],0.)
    # Any positive depth in [0,50) denotes the modeled inclusion in the
    # existing ocean calculation. Unresolved frames get a separate class.
    position = np.where(np.isfinite(offset),np.digitize(offset,[0.,50.]),3)
    stats = {"depth_km":depth,"reverse":(fault==0).astype(float),"offset_km":offset,
             "t_axis_deg":slab(axis),"abs_offset_km":abs(offset),"angle_deg":angle,"stress_kpa":stress,
             "year_kpa":h.year.mean(axis=1),"far_kpa":h.far.mean(axis=1),
             "both_positive":(stable>0).astype(float),"both_negative":(stable<0).astype(float),
             "earlier_small":background.astype(float)}
    axis_group = np.digitize(stats["t_axis_deg"],[30.,60.])
    axis_group[~np.isfinite(stats["t_axis_deg"])] = 3
    joint = ((4*p.cell+fault)*4+position)*3+stable
    strata = {"cell":p.cell,"axis":4*p.cell+axis_group,"joint":joint,"fault":4*p.cell+fault,"slab":4*p.cell+position,
              "stress_sign":3*p.cell+stable,"depth":2*p.cell+(depth>=100.)}
    return {k:exact(p,case,pool,g,stats if k in ("cell","fault") else None) for k,g in strata.items()}

def year_check(p,case):
    years = np.unique(p.year[case])
    keep = p.year[None,:]!=years[:,None]
    base = c.contrasts(c.means(p,keep))
    rest = c.contrasts(c.means(p,keep&~case))
    return [dict(year=int(year),removed=int((case&~g).sum()),base=terms(a),
                 remaining=terms(b),decrease=terms(a-b))
            for year,g,a,b in zip(years,keep,base,rest,strict=True)]
