"""Check whether prior larger earthquakes track the M4 neighbor effect."""
import json

import numpy as np

if __package__:
    from . import loading_clusters as clusters, loading_magnitude_pairs as pairs
else:
    import loading_clusters as clusters, loading_magnitude_pairs as pairs

YEAR = 365.25
GAP = 7.
HISTORY = GAP+6.*YEAR
FIRST = int(np.datetime64("1986-01-01").astype(int))
THRESHOLD = 5.5


def windows(lag):
    """Exclude the tested week. Compare a full year to the five years before it."""
    return (lag>GAP)&(lag<=GAP+YEAR),(lag>GAP+YEAR)&(lag<=HISTORY)


def counts(events,targets,km,dz):
    # All eligible Global CMT sources, even across a cell boundary.
    data = events[events[:,4]>=THRESHOLD]
    radial = pairs.frame(data[:,1],data[:,2])[:,0]
    bases = pairs.frame(targets[:,1],targets[:,2])[:,0]
    n = np.zeros((len(targets),2),int)
    for i,(t,_,_,z) in enumerate(targets):
        a,b = np.searchsorted(data[:,0],[t-HISTORY,t-GAP])
        arc = 6371.*np.arccos(np.clip(radial[a:b] @ bases[i],-1.,1.))
        keep = (arc<=km)&(abs(data[a:b,3]-z)<=dz)
        for j,w in enumerate(windows(t-data[a:b,0])):
            n[i,j] = (keep&w).sum()
    return n


def mean(values):
    return float(np.mean(values)) if len(values) else None


def mechanisms(x,p,flag):
    """Compare signed double couples for fully covered six-year histories."""
    i = p.ids
    eligible = x.time[i]>=FIRST+HISTORY
    sources = np.flatnonzero(x.deep & (x.mw>=THRESHOLD))
    lag = x.time[i,None]-x.time[sources]
    r,s = np.where(eligible[:,None]&(lag>GAP)&(lag<=HISTORY))
    dist,dz,sim = pairs.geometry(pairs.frame(x.lat,x.lon),x.depth,pairs.tensors(x.dc),i[r],sources[s]).T
    close = (dist<=100.)&(dz<=40.)
    label = sim>=.7
    by_window = []
    for use in windows(lag[r,s]):
        keep = close&use
        n = np.bincount(r[keep],minlength=len(i))
        same = np.bincount(r[keep&label],minlength=len(i))
        by_window.append((n,same))
    def describe(mask):
        out = {"targets":int((mask&eligible).sum())}
        both = mask&(by_window[0][0]>0)&(by_window[1][0]>0)
        out["paired_targets"] = int(both.sum())
        for key,(n,same) in zip(("recent","previous"),by_window,strict=True):
            use = (n>0)&mask
            out[key] = {"targets":int(use.sum()),"comparisons":int(n[use].sum()),
                        "similar":int(same[use].sum()),"mean_share":mean(same[use]/n[use]),
                        "paired_share":mean(same[both]/n[both])}
        return out
    return {"all":describe(np.ones(len(i),bool)),"flagged":describe(flag),
            "by_era":[describe(g) for g in p.g]}


def conditional(p,flag,strata):
    """Remove exactly the same number in each group in every shuffle."""
    rng = np.random.default_rng(61431)
    n = len(flag)
    keep = np.tile(~flag,(clusters.op.DRAWS,1))
    expected = np.zeros(n)
    movable = 0
    for k in np.unique(strata):
        group = strata==k
        expected[group] = (~flag[group]).mean()
        if flag[group].any() and (~flag[group]).any():
            movable += int(flag[group&(p.era!=1)].sum())
            keep[:,group] = rng.permuted(keep[:,group],axis=1)
    # Group counts fix each cell/era/half denominator. Fractional inclusion
    # therefore gives the exact expectation under uniform reassignment.
    rows = np.vstack([np.ones(n),~flag,expected,keep])
    result = clusters.contrasts(clusters.means(p,rows))
    out = {"movable_endpoint_flags":movable}
    for j,name in enumerate(("pa","projection")):
        baseline,actual,avg = result[:3,j]
        draws = result[3:,j]-baseline
        out[name] = {"baseline":baseline,"screened":actual,"change":actual-baseline,
                     "expected_change":avg-baseline,"unexplained_change":actual-avg,
                     "lower_tail":clusters.op.m2.tail(baseline-actual,-draws),
                     **clusters.op.ranges(draws)}
    return out


def compare(x,p,flag):
    flag = np.asarray(flag,bool)
    i = p.ids
    if flag.shape!=(len(i),) or not np.all(x.deep[i]):
        raise ValueError("deep targets and M4 flags must align")
    src = json.loads(clusters.SOURCE.read_text())
    events = np.array(src["events"])
    idx = np.array([v["event"] for v in src["targets"]])
    if (src["panel_sha256"]!=clusters.state.sha(clusters.op.SOURCE) or
            np.any(np.diff(events[:,0])<=0.) or events[-1,0]>=clusters.rate.BOUND[-1] or
            not np.allclose(events[idx],np.column_stack([x.time,x.lat,x.lon,x.depth,x.mw]),
                            rtol=0.,atol=1.e-8)):
        raise ValueError("different Global CMT history")
    targets = events[idx[i],:4]
    if targets[:,0].min()-HISTORY<events[0,0]:
        raise ValueError("insufficient baseline")
    key = 6*p.cell+2*p.era+(~p.hit[:,0])
    out = {"mw_min":THRESHOLD,"gap_days":GAP,"year_days":YEAR,
           "mechanisms":mechanisms(x,p,flag),"by_cell_era_half":conditional(p,flag,key)}
    for name,km,dz in (("local",100.,40.),("close",50.,25.)):
        n = counts(events,targets,km,dz)
        high = 5*n[:,0]>n[:,1]
        def describe(g):
            return {"targets":int(g.sum()),"recent_mean":mean(n[g,0]),"prior_annual_mean":mean(n[g,1]/5.),
                    "no_history":int((g&(n.sum(axis=1)==0)).sum()),"high":int((g&high).sum()),
                    "flagged":int((g&flag).sum()),"high_flagged":int((g&high&flag).sum())}
        out[name] = {"horizontal_km":km,"depth_gap_km":dz,"all":describe(np.ones(len(i),bool)),
                     "by_era":[describe(g) for g in p.g],"flagged":describe(flag),
                     "unflagged":describe(~flag),"conditional":conditional(p,flag,2*key+high)}
    return out
