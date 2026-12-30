"""Local M4 sequences and earlier comparison weeks at unchanged receivers."""
from types import SimpleNamespace

import numpy as np

if __package__:
    from . import loading_clusters as c, loading_cluster_comcat as com, loading_m4_coverage as cov
else:
    import loading_clusters as c, loading_cluster_comcat as com, loading_m4_coverage as cov

WEEKS = 13


def edges(records,targets,km=50.,dz=25.,minutes=10.):
    """Retain identities so a source shared across windows is sampled once."""
    if not 0.<minutes<10080. or (np.diff(records[:,0])<0).any():
        raise ValueError("expected a valid margin and sorted ComCat entries")
    t = targets[:,0]
    first = np.searchsorted(records[:,0],t-WEEKS*7.)
    end = np.searchsorted(records[:,0],t-minutes/1440.)
    locations = cov.frame(targets[:,1],targets[:,2])[:,0]
    kept = []
    for j,(a,b) in enumerate(zip(first,end,strict=True)):
        _,lat,lon,z,_ = records[a:b].T
        close = abs(z-targets[j,3])<=dz
        ids = np.flatnonzero(close)
        dot = cov.frame(lat[close],lon[close])[:,0] @ locations[j]
        ids = ids[6371.*np.arccos(np.clip(dot,-1.,1.))<=km]
        kept.extend((j,a+k) for k in ids)
    row,source = np.asarray(kept,int).reshape(-1,2).T
    lag = t[row]-records[source,0]
    # Upper lag boundary is inclusive. Each comparison week has the
    # same ten-minute gap immediately before its own reference time.
    week = np.ceil(lag/7.).astype(int)-1
    keep = records[source,0] < t[row]-7.*week-minutes/1440.
    row,source,lag,week = (a[keep] for a in (row,source,lag,week))
    return SimpleNamespace(row=row,source=source,lag=lag,week=week,m=records[source,4],
                           n=len(t),valid=t>=com.START+WEEKS*7.)


def counts(e,select):
    z = np.zeros((e.n,WEEKS),int)
    np.add.at(z,(e.row[select],e.week[select]),1)
    return z


def masks(e):
    small = (e.m>=4.)&(e.m<4.75)
    large = e.m>=4.8
    def has(mask):
        return counts(e,mask)[:,0]>0
    n = counts(e,small)[:,0]
    masks = {"small":n>0,"large":has(large),"any":has(small|large),
             "literal":has(small&(e.m<=4.7)),"small_only":(n>0)&~has(large),
             "low":has(small&(e.m<4.4)),"high":has(small&(e.m>=4.4)),
             "day":has(small&(e.lag<=1.)),"days2_7":has(small&(e.lag>1.)),
             "one":n==1,"repeat":n>=2}
    for j in (42,45,46,47):
        masks["floor"+str(j)] = has(small&(e.m>=j/10))
    return masks


def matched_weeks(p,e,draws):
    """Compare the immediately preceding week with the prior twelve weeks."""
    n = counts(e,(e.m>=4.)&(e.m<4.75))
    good = e.valid
    flagged = n>0
    # Synchronize the selected offset across targets in each calendar year.
    rng = np.random.default_rng(837112)
    years,iy = np.unique(p.year,return_inverse=True)
    offsets = rng.integers(1,WEEKS,size=(len(draws),len(years)))[:,iy]
    controls = np.take_along_axis(flagged.T,offsets,axis=0)
    raw = c.contrasts(c.means(p,good))[0]
    week = c.contrasts(c.means(p,(~flagged.T)&good))
    placebo = c.contrasts(c.means(p,(~controls)&good))-raw
    out = {"targets":int(good.sum()),"weeks":WEEKS,"by_era":[]}
    for group in [good,*p.g]:
        g = group&good
        w = draws*g
        diff = flagged[:,0]-flagged[:,1:].mean(axis=1)
        summary = {"n":int(g.sum()),"events":n[g].sum(axis=0).tolist(),
                   "targets":flagged[g].sum(axis=0).tolist(),
                   "baseline_targets":flagged[g,1:].sum(axis=0).mean(),
                   "baseline_events":n[g,1:].sum(axis=0).mean(),
                   "fraction_difference":diff[g].mean(),
                   "fraction_difference_years":c.op.ranges(c.op.ratio(w @ diff,w.sum(axis=1)))}
        if group is good:
            out["all"] = summary
        else:
            out["by_era"].append(summary)
    for j,k in enumerate(("pa","projection")):
        actual = week[0,j]-raw[j]
        out[k] = {"base":raw[j],"change":actual,"by_week_change":(week[:,j]-raw[j]).tolist(),
                  "control_mean":placebo[:,j].mean(),"lower_tail":c.op.m2.tail(-actual,-placebo[:,j]),
                  **c.op.ranges(placebo[:,j])}
    return out


def thinning(p,e,records,counts_in,counts_out,x):
    """Cap relative reporting by synthetic thinning of actual small neighbors."""
    use = (e.week==0)&(e.m>=4.)&(e.m<4.75)
    src,inv = np.unique(e.source[use],return_inverse=True)
    rows = e.row[use]
    rec = records[src]
    site = cov.nearest(rec[:,1],rec[:,2],x.center)[0]
    era = np.searchsorted(cov.DAYS,rec[:,0],side="right")
    band = cov.band(rec[:,4])
    u = np.random.default_rng(92133).random((c.op.DRAWS,len(src)))
    targets = np.unique(rows)
    rank = np.random.default_rng(60881).random((len(u),len(targets))).argsort(axis=1)
    base = c.contrasts(c.means(p,np.ones(e.n)))[0]
    out = {}
    for k,a,group in (("surrounding",counts_out,x.region[site]),
                      ("surrounding_pooled",counts_out.sum(axis=0,keepdims=True),np.zeros(len(src),int)),
                      ("inside_pooled",counts_in.sum(axis=0,keepdims=True),np.zeros(len(src),int)),
                      ("inside_cell",counts_in,site)):
        r = cov.retention(a)
        selected = u<r[group,era,band]
        keep = np.ones((len(u),e.n),bool)
        # A single retained source suffices to exclude a target.
        for j,i in zip(rows,inv,strict=True):
            keep[:,j] &= ~selected[:,i]
        z = c.contrasts(c.means(p,keep))
        random_keep = np.ones_like(keep)
        random_keep[:,targets] = rank>=(~keep).sum(axis=1,keepdims=True)
        matched = c.contrasts(c.means(p,random_keep))
        v = {"retention":r.tolist(),"excluded_mean":(~keep).sum(axis=1).mean(),
             "excluded_by_era":((~keep).mean(axis=0) @ p.g.T).tolist()}
        for j,name in enumerate(("pa","projection")):
            v[name] = {"mean":z[:,j].mean(),"change":z[:,j].mean()-base[j],
                       "same_count_change":matched[:,j].mean()-base[j],
                       "paired_difference":c.op.ranges(z[:,j]-matched[:,j]),
                       **c.op.ranges(z[:,j])}
        out[k] = v
    return out


def quiet_windows(targets,events):
    """Repeat the Global CMT exclusion at each comparison time."""
    data = events[events[:,4]>=5.5]
    radial = cov.frame(data[:,1],data[:,2])[:,0]
    centers = cov.frame(targets[:,1],targets[:,2])[:,0]
    ok = np.ones((len(targets),WEEKS),bool)
    for i,t in enumerate(targets[:,0]):
        start,end = np.searchsorted(data[:,0],[t-7.*WEEKS,t])
        dist = 6371.*np.arccos(np.clip(radial[start:end] @ centers[i],-1.,1.))
        lag = t-data[start:end,0][dist<=200.]
        ok[i,np.ceil(lag/7.).astype(int)-1] = False
    return ok


def screened_weeks(p,e,draws,quiet):
    n = counts(e,(e.m>=4.)&(e.m<4.75))
    if not quiet[:,0].all():
        raise ValueError("original quiet screen changed")
    possible = quiet[:,1:]
    good = e.valid&possible.any(axis=1)
    # Share a random ordering of the twelve weeks within each year.
    # Take the first week eligible at the receiver.
    years,iy = np.unique(p.year,return_inverse=True)
    ranks = np.random.default_rng(9351).random((len(draws),len(years),WEEKS-1))
    slots = np.empty((len(draws),e.n),int)
    for j,valid in enumerate(possible):
        slots[:,j] = np.where(valid,ranks[:,iy[j]],np.inf).argmin(axis=1)+1
    moved = np.take_along_axis(n.T,slots,axis=0)>0
    flag = n[:,0]>0
    baseline = c.contrasts(c.means(p,good))[0]
    change = c.contrasts(c.means(p,good&~flag))[0]-baseline
    trials = c.contrasts(c.means(p,good&~moved))-baseline
    expected = ((n[:,1:]>0)&possible).sum(axis=1)/np.maximum(possible.sum(axis=1),1)
    out = {"n":int(good.sum()),"eligible_weeks":int(possible[good].sum()),"by_era":[]}
    for j,g in enumerate([good,*p.g]):
        select = g&good
        w = draws*select
        v = {"n":int(select.sum()),"observed":int(flag[select].sum()),
             "expected":expected[select].sum(),"difference_years":c.op.ranges(
                 c.op.ratio(w @ (flag-expected),w.sum(axis=1)))}
        if j==0:
            out["all"] = v
        else:
            out["by_era"].append(v)
    for j,k in enumerate(("pa","projection")):
        out[k] = {"change":change[j],"control_mean":trials[:,j].mean(),
                  "lower_tail":c.op.m2.tail(-change[j],-trials[:,j]),**c.op.ranges(trials[:,j])}
    return out
