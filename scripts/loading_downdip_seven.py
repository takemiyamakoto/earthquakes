"""Descriptive scale checks for the previously selected seven centroids."""
from itertools import combinations, islice

import numpy as np

if __package__:
    from . import loading_downdip_pairs as pairs
else:
    import loading_downdip_pairs as pairs


def subsets(x,controls):
    """Count every set once, including sets sharing several earthquakes."""
    ids = np.flatnonzero(controls)
    targets = np.flatnonzero(x.cases)
    n = len(targets)
    if n!=7 or len(ids)<n or (controls&x.cases).any():
        raise ValueError("expected separate seven-case and comparison sets")
    options = combinations(ids,n)
    values = {"any":[],"alignment":[],"alignment_years":[]}
    while batch:=list(islice(options,10000)):
        j = np.asarray(batch)
        mean = x.cos[j].mean(axis=1)
        orientation = x.extension[j].sum(axis=1)==x.extension[targets].sum()
        years = np.sort(x.year[j],axis=1)
        similar = ((years==2016).sum(axis=1)==3)&((np.diff(years,axis=1)!=0).sum(axis=1)==4)
        values["any"].append(mean)
        values["alignment"].append(mean[orientation])
        values["alignment_years"].append(mean[orientation&similar])
    out = {}
    observed = x.cos[targets].mean()
    for name,batches in values.items():
        v = np.concatenate(batches)
        out[name] = dict(sets=len(v),at_most=int((v<=observed+1.e-10).sum()),observed=observed,
                         mean=v.mean() if len(v) else None,
                         span=[v.min(),v.max()] if len(v) else None,
                         central_95=np.percentile(v,[2.5,97.5]).tolist() if len(v) else None)
    return out


def analogues(x,controls,stress=True):
    """Determine the assignment before reading either response."""
    i,j = np.flatnonzero(x.cases),np.flatnonzero(controls)
    if (controls&x.cases).any():
        raise ValueError("overlapping samples")
    z = np.column_stack([x.t/30.,x.p/30.,x.depth/25.,x.offset/25.,x.mw/.5])
    if stress:
        z = np.column_stack([z,np.arcsinh(x.stress/10.)])
    cost = ((z[i,None]-z[j])**2).sum(axis=2)
    cost[x.extension[i,None]!=x.extension[j]] = np.inf
    a,b = pairs.assign(cost)
    v,w = i[a],j[b]
    comparisons = []
    for label,r,s,d in zip(a,v,w,cost[a,b],strict=True):
        comparisons.append(dict(case=chr(65+int(label)),distance=np.sqrt(d),
                                t_gap_deg=abs(x.t[r]-x.t[s]),p_gap_deg=abs(x.p[r]-x.p[s]),
                                depth_gap_km=abs(x.depth[r]-x.depth[s]),
                                offset_gap_km=abs(x.offset[r]-x.offset[s]),
                                mw_gap=abs(x.mw[r]-x.mw[s]),
                                stress_gap_kpa=abs(x.stress[r]-x.stress[s]),
                                same_class=bool(x.fault[r]==x.fault[s]),
                                cosine=x.cos[r],other_cosine=x.cos[s]))
    return dict(n=len(a),rows=comparisons,grids=len(np.unique(x.slab[w])),
                negative=int((x.cos[w]<0).sum()),mean=x.cos[w].mean() if len(w) else None,
                mean_pa=x.pa[w].mean() if len(w) else None)
