"""Tidal interaction on observed and jointly shifted annual clocks."""
import numpy as np

DRAWS = 1999
OUTCOMES = ("cosine","pa")
GROUPS = ("all","t_closer","p_closer")
HALVES = ("reinforcing","opposing")


def finite(v):
    return float(v) if np.isfinite(v) else None


def interval(values):
    good = values[np.isfinite(values)]
    return dict(draws=len(good),central_95=np.percentile(good,[2.5,97.5]).tolist() if len(good) else None)


def ratio(a,b):
    return np.divide(a,b,out=np.full_like(a,np.nan,dtype=float),where=b>0.)


def totals(extension,small,opposing,phase,pa):
    """For each clock column sum by alignment, tidal half and small-neighbor flag."""
    o,y,s = [v[:,None] if v.ndim==1 else v for v in map(np.asarray,(opposing,phase,pa))]
    code = 4*extension[:,None].astype(int)+2*o+small[:,None]
    index = (code+8*np.arange(o.shape[1])).ravel()
    def sums(v):
        return np.bincount(index,weights=v,minlength=o.shape[1]*8).reshape(-1,2,2,2)
    return np.stack([sums(None),sums(y.ravel()),sums(s.ravel())],axis=-1)


def contrasts(a):
    """Opposition minus reinforcement in flagged minus other earthquakes."""
    out = {}
    for group,b in zip(GROUPS,(a.sum(axis=1),a[:,1],a[:,0]),strict=True):
        values = ratio(b[...,1:],b[...,:1])
        diff = values[:,:,1]-values[:,:,0]
        for j,key in enumerate(HALVES):
            out[group+"_"+key] = values[:,j,1]
            out[group+"_"+key+"_difference"] = diff[:,j]
        out[group+"_gap"] = diff[:,1]-diff[:,0]
    out["interaction"] = out["t_closer_gap"]-out["p_closer_gap"]
    return out


def counts(x,g,small=None):
    selected = x.small if small is None else small
    return totals(x.extension[g],selected[g],x.opp[g],x.cos[g],x.pa[g])


def observed(x,g,small=None):
    a = counts(x,g,small)
    result = {"n":int(g.sum())}
    for name,v in contrasts(a).items():
        result[name] = {k:finite(y) for k,y in zip(OUTCOMES,v[0],strict=True)}
    for group,b in zip(GROUPS,(a.sum(axis=1),a[:,1],a[:,0]),strict=True):
        for j,key in enumerate(HALVES):
            other,flagged = b[0,j]
            result[group+"_"+key].update(n=int(flagged[0]),others=int(other[0]),
                                          other_cosine=finite(ratio(other[1],other[0])),
                                          other_pa=finite(ratio(other[2],other[0])))
    return result


def inference(x,g):
    """Resample blocks and change clocks. Never shift mechanisms independently."""
    rng = np.random.default_rng(451207)
    groups = [g&(x.year==k) for k in np.unique(x.year[g])]
    annual = np.stack([totals(x.extension[h],x.small[h],x.oppositions[h],
                              x.phases[h],x.excess[h]) for h in groups])
    slabs = np.concatenate([counts(x,g&(x.slab==key)) for key in np.unique(x.slab[g])])
    base = annual[:,0].sum(axis=0,keepdims=True)
    if not np.allclose(base,slabs.sum(axis=0),atol=1.e-7,rtol=0.):
        raise ValueError("different spatial and temporal cohorts")

    def resample(blocks):
        n = len(blocks)
        w = rng.multinomial(n,np.full(n,1./n),DRAWS)
        return contrasts(np.tensordot(w,blocks,axes=1))

    years,space = resample(annual[:,0]),resample(slabs)
    shifts = rng.integers(annual.shape[1],size=(DRAWS,len(groups)))
    clocks = contrasts(annual[np.arange(len(groups)),shifts].sum(axis=1))
    out = {}
    for name,v in contrasts(base).items():
        entry = {}
        for j,key in enumerate(OUTCOMES):
            z = clocks[name][:,j]
            valid = z[np.isfinite(z)]
            tail = ((1+int((abs(valid)>=abs(v[0,j])-1.e-10).sum()))/(len(valid)+1)
                    if len(valid) and np.isfinite(v[0,j]) else None)
            entry[key] = dict(value=finite(v[0,j]),years=interval(years[name][:,j]),
                              slabs=interval(space[name][:,j]),clock=interval(z),clock_tail=tail)
        out[name] = entry
    return out


def population(x,g):
    """Describe angles and signs without conditioning on M2 sign."""
    def group(h):
        def mean(v):
            return v[h].mean() if h.any() else None
        return dict(n=int(h.sum()),negative=int((h&(x.cos<0.)).sum()),
                    t_closer=int((h&x.extension).sum()),t_mean=mean(x.t),p_mean=mean(x.p),
                    cosine=mean(x.cos),pa=mean(x.pa),both_positive=int((h&x.positive).sum()),
                    both_negative=int((h&x.negative).sum()))
    return {key:{k:group(g&half&h) for k,h in (("flagged",x.small),("others",~x.small))}
            for key,half in zip(HALVES,(~x.opp,x.opp),strict=True)}


def trend(x,g,era=False):
    """Estimate the change of the opposition gap per unit signed alignment.

    Use an unpenalized full factorial in the binary exposure, opposition,
    and continuous alignment. Include nuisance columns additively. Return
    no partial coefficient if its residual leverage is numerically zero.
    """
    a = x.alignment[g]
    z = ((x.era[g]==2) if era else x.small[g]).astype(float)
    o = x.opp[g].astype(float)
    exposure = z*o*a
    base = np.column_stack([np.ones(len(a)),a,z,o,z*o,z*a,o*a])

    def indicators(row):
        return (row[:,None]==np.unique(row)[None,1:]).astype(float)

    history = np.arcsinh(np.stack([x.stress[g],x.short[g],x.far[g]],axis=1)/10.)
    geo = np.column_stack([indicators(x.slab[g]),indicators(x.year[g]),indicators(x.fault[g]),
                           x.depth[g],x.dip[g],x.offset[g],x.mw[g],np.log1p(x.amp[g]),
                           x.free[g],history,x.used[g]==0,x.year_used[g]==0,x.omitted[g]>0])
    y = np.column_stack([x.cos[g],x.pa[g]])

    def estimate(selection,adjusted):
        nuisance = np.column_stack([base,geo]) if adjusted else base
        q,t = nuisance[selection],exposure[selection]
        r = t-q @ np.linalg.lstsq(q,t,rcond=None)[0]
        if r@r<1.e-9:
            return np.full(2,np.nan)
        return r @ y[selection]/(r@r)

    out = {}
    for label,adjusted in (("raw",False),("adjusted",True)):
        point = estimate(np.ones(len(a),bool),adjusted)
        out[label] = {k:finite(v) for k,v in zip(OUTCOMES,point,strict=True)}
        if adjusted:
            for key,values in (("year",x.year[g]),("slab",x.slab[g])):
                vals = np.array([estimate(values!=v,True) for v in np.unique(values)])
                entry = {}
                for name,s in zip(OUTCOMES,vals.T,strict=True):
                    valid = s[np.isfinite(s)]
                    entry[name] = dict(n=len(valid),span=[valid.min(),valid.max()] if len(valid) else None)
                out["omit_"+key] = entry
    return out


def endpoints(x,eligible,location):
    """Equal spatial means on common endpoint support. Keep both arms paired."""
    keys = np.unique(location[eligible])
    years = np.unique(x.year[eligible])
    rng = np.random.default_rng(81402)
    years_array = np.zeros((DRAWS+1,len(years)),int)
    years_array[0] = 1
    for g in (years<2000,(years>=2000)&(years<2014),years>=2014):
        n = int(g.sum())
        if n:
            years_array[1:,g] = rng.multinomial(n,np.full(n,1./n),size=DRAWS)

    def terms(vals):
        return {key:dict(value=finite(v[0]),**interval(v[1:])) for key,v in zip(OUTCOMES,vals.T,strict=True)}

    def blocks(mask):
        ids = np.flatnonzero(mask&eligible)
        i = np.searchsorted(years,x.year[ids])
        j = np.searchsorted(keys,location[ids])
        groups = np.zeros((len(years),len(keys),3,2,3))
        np.add.at(groups,(i,j,x.era[ids],x.opp[ids].astype(int)),
                  np.column_stack([np.ones(len(i)),x.cos[ids],x.pa[ids]]))
        return groups

    def support(v):
        return (v[:,:,::2,:,0]>0).all(axis=(2,3))

    def score(v,ok):
        means = ratio(v[...,1:],v[...,:1])
        # Early and late use exactly the same places. The middle era
        # additionally requires both halves in that era for its means.
        good = ok[:,:,None]&(v[...,0]>0).all(axis=3)
        avg = ratio(np.where(good[...,None,None],means,0.).sum(axis=1),
                    good.sum(axis=1)[...,None,None])
        return avg,(avg[:,2,0]-avg[:,0,0])-(avg[:,2,1]-avg[:,0,1])

    out = {}
    all_rows = np.ones(len(x.year),bool)
    full = blocks(all_rows)
    arms = {"all":all_rows,"no_late_cases":~(x.small&x.opp&(x.era==2)),
            "no_small":~x.small,"no_2016":x.year!=2016,"t_closer":x.extension}
    for key,flag in arms.items():
        kept = blocks(flag)
        usable = support(kept.sum(axis=0,keepdims=True))[0]
        if not usable.any():
            out[key] = dict(places=0)
            continue
        # A location with no support in the observed sample cannot
        # acquire it by resampling years. Drop those columns early.
        a,b = (np.tensordot(years_array,data[:,usable],axes=1) for data in (full,kept))
        ok = support(a)&support(b)
        _,raw = score(a,ok)
        table,v = score(b,ok)
        # Keep middle-period counts aligned with the same two-sided
        # coverage used for that era's means.
        available = b[0,:,:,:,0]
        kept_counts = np.where((available>0).all(axis=2,keepdims=True),available,0.)
        out[key] = dict(places=int(ok[0].sum()),median_places=float(np.median(ok[1:].sum(axis=1))),
                        middle_places=int((ok[0]&(b[0,:,1,:,0]>0).all(axis=1)).sum()),
                        counts=kept_counts.sum(axis=0).astype(int).tolist(),
                        means=[[[finite(z) for z in y] for y in era] for era in table[0]],
                        contrast=terms(v),matched_base=terms(raw),change=terms(v-raw))
    return out
