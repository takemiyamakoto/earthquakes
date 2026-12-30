"""Does opposition amplify the change in deep M2 excess at the original sites?

Only aggregate results leave the cache. All stresses are in Pa and all
times are from the pinned Global CMT histories through December 2025.
"""
import json
from types import SimpleNamespace

import numpy as np

if __package__:
    from . import loading_beats as beats, loading_m2 as m2, loading_state as state
    from . import loading_gps as gps
else:
    import loading_beats as beats, loading_m2 as m2, loading_state as state
    import loading_gps as gps

PREVIOUS = state.STUDY/"beats-results.json"
PLAN = state.STUDY/"opposition-plan.md"
SOURCE = state.CACHE/"opposition.json"
DRAWS = state.cycle.DRAWS
N = 11
HALVES = ("reinforcing","opposing")
ERAS = ((1986,1999),(2000,2013),(2014,2025))


def regions(centers):
    ids = np.arange(len(centers))
    for i, a in enumerate(centers):
        for j,b in enumerate(centers[:i]):
            if gps.distance(a,b) <= 700.:
                ids[ids==ids[i]] = ids[j]
    return np.unique(ids,return_inverse=True)[1]


def load():
    old = json.loads(PREVIOUS.read_text())
    src = json.loads(SOURCE.read_text())
    if src["beats_sha256"] != state.sha(PREVIOUS):
        raise ValueError("different original panel")
    centers = np.array([v["center"] for v in old["cells"]])
    weights = np.array([v["weight"] for v in old["cells"]])
    rows = src["targets"]
    fields = ("time","year","lat","lon","depth","mw","free","fault","cell","quiet","quiet5","quiet_any")
    x = SimpleNamespace(**{k:np.array([v[k] for v in rows]) for k in fields})
    if (len(centers)!=N or (x.year<1977).any() or (x.year>2025).any() or
            not np.isclose(weights.sum(),1.) or not np.all(np.diff(x.time)>=0.) or
            np.any((x.cell<0)|(x.cell>=N)) or np.any(x.quiet5 & ~x.quiet) or np.any(x.quiet_any & ~x.quiet5)):
        raise ValueError("invalid interval, weights, group, ordering or quiet flags")
    x.weight, x.center, x.region = weights, centers, regions(centers)
    x.deep = x.depth>70.
    mapped = np.column_stack((np.floor(x.lat+.5), (np.floor(x.lon+.5)+180)%360-180))
    if (not np.array_equal(mapped,centers[x.cell]) or
            not np.all((x.depth>0.) & (x.depth<=150.) & (x.deep | (x.depth<=40.)))):
        raise ValueError("location or depth mismatch")
    clock = m2.complex_pair(np.array([v["times"] for v in rows]).reshape(len(rows),127,4,2))
    response = m2.complex_pair([v["response"] for v in rows])
    x.raw = clock*response[:,None,:]
    x.stress = x.raw.real-x.raw.real.mean(axis=1,keepdims=True)
    x.arrow = m2.unit(x.raw)
    x.alignment, x.modulation = beats.interference(x.raw[:,:,0],x.raw[:,:,1])
    x.sky = beats.interference(clock[:,:,0],clock[:,:,1])[0]
    x.clock_residual = np.zeros(len(rows))
    x.clock_n = np.zeros(len(rows),int)
    for i,row in enumerate(rows):
        trials = m2.complex_pair(row["month"])*response[i,0]
        if abs(trials[0]-x.raw[i,0,0])>1.e-7 or not 28<=len(trials)<=31:
            raise ValueError("different day zero or calendar")
        x.clock_residual[i],x.clock_n[i] = clock_residual(trials,x.raw[i,0,1])
    x.old = old
    return x


def clock_residual(m, solar):
    """Fixed S2 and fixed half of the local cycle, same receiver and month."""
    aligned = (m*solar.conjugate()).real >= 0.
    same = aligned==aligned[0]
    return m[0].real-m[same].real.mean(), int(same.sum())


def weights(cell, keep, weight):
    """Original cell weights divided among the current events of each cell."""
    n = np.bincount(cell[keep],minlength=len(weight))
    covered = weight[n>0].sum()
    if covered<=0:
        raise ValueError("empty depth and era")
    return keep*weight[cell]/np.maximum(n[cell],1)/covered


def groups(x, keep, eras, deep=True):
    return np.array([keep & (x.deep==deep) & (x.year>=a) & (x.year<=b) for a,b in eras])


def means(w, y):
    return np.divide(w @ y,w.sum(axis=1),out=np.full(len(w),np.nan,dtype=y.dtype),
                     where=w.sum(axis=1)>0.)


def contrast(v):
    """Final minus initial in each half, then reinforcing minus opposing."""
    delta = v[..., -1,:]-v[..., 0,:]
    return delta[...,0]-delta[...,1]


def split_weights(w, hit):
    return np.stack((w*hit,w*~hit),axis=1)


def components(w, amp, direction, offset):
    """Break weighted, centered amplitude × phase projection into four terms."""
    a = means(w,amp)
    d = means(w,direction)
    cov = means(w,amp*direction)-a*d
    baseline = means(w,offset)
    return {"amplitude":(a[-1]-a[0])*(d[-1]+d[0])/2.,
            "direction":(d[-1]-d[0])*(a[-1]+a[0])/2.,
            "covariance":cov[-1]-cov[0], "centering":baseline[0]-baseline[-1]}


def covariance_parts(w, a, z, site):
    """Split amplitude × phase covariance between and within occupied strata."""
    group, ix = np.unique(site,return_inverse=True)
    mass = np.bincount(ix,weights=w,minlength=len(group))
    avg = lambda q: np.bincount(ix,weights=w*q)/np.where(mass>0.,mass,1.)
    ma, mz = avg(a), avg(z)
    between = np.average(ma*mz,weights=mass)-np.average(a,weights=w)*np.average(z,weights=w)
    within = np.average((a-ma[ix])*(z-mz[ix]),weights=w)
    return np.array([between,within])


def describe(x, event_weights, hit, y):
    w = event_weights*hit
    if np.any(w.sum(axis=1)==0.):
        raise ValueError("empty alignment half")
    weights_norm = w/w.sum(axis=1,keepdims=True)
    unit = weights_norm @ x.arrow[:,0,0]
    stress = weights_norm @ y
    raw = x.raw[:,0,0]
    a = abs(raw)
    pieces = components(w,a,x.arrow[:,0,0].real,raw.real-y)
    levels = {}
    for key, site in (("cell",x.cell), ("cell_and_fault",4*x.cell+x.fault)):
        by_era = np.array([covariance_parts(r,a,x.arrow[:,0,0].real,site) for r in w])
        delta = by_era[-1]-by_era[0]
        if abs(delta.sum()-pieces["covariance"])>1.e-6:
            raise ValueError("incomplete covariance split")
        levels[key] = {"between_pa":delta[0],"within_pa":delta[1]}
    if abs(sum(pieces.values())-(stress[-1]-stress[0]))>1.e-6:
        raise ValueError("decomposition changed outcome")
    return {"means_pa":stress.tolist(), "change_pa":stress[-1]-stress[0],
            "s2_pa":(weights_norm @ x.stress[:,0,1]).tolist(),
            "combined_pa":(weights_norm @ x.stress[:,0,:2].sum(axis=1)).tolist(),
            "amplitude_pa":(weights_norm @ a).tolist(),
            "envelope_pa":(weights_norm @ abs(x.raw[:,0,0]+x.raw[:,0,1])).tolist(),
            "components_pa":pieces, "covariance":levels, "counts":(w>0).sum(axis=1).tolist(),
            "cells":[len(np.unique(x.cell[row>0])) for row in w],
            "phase_h":[m2.hours(v) for v in unit], "rotation_h":m2.hours(unit[-1]*unit[0].conj()),
            "r":abs(unit).tolist(),"projection":unit.real.tolist()}


def value(w, hit, y):
    split = split_weights(w,hit)
    n = split.sum(axis=-1)
    if not (n>0).all():
        return None
    return float(contrast((split @ y)/n))


def paired(cell, g, hit, y, weight):
    """A cell enters only when both halves are represented at both ends."""
    membership = (np.arange(len(weight))[:,None]==cell)
    w = membership[:,None,None,:]*split_weights(g[[0,-1]],hit)[None,:,:,:]
    counts = w.sum(axis=3)
    valid = (counts>0).all(axis=(1,2))
    v = (w @ y)/np.maximum(counts,1)
    effect = contrast(v)
    out = {"count":int(valid.sum()), "positive":int((effect[valid]>0.).sum()),
           "counts":counts.tolist(),
           "by_cell_pa":[float(e) if ok else None for e,ok in zip(effect,valid,strict=True)]}
    if valid.any():
        avg = np.average(v[valid],axis=0,weights=weight[valid])
        common = np.array([weights(cell,row & valid[cell],weight) for row in g[[0,-1]]])
        out.update({"contrast_pa":contrast(avg), "means_pa":avg.tolist(),
                    "pooled_same_cells_pa":value(common,hit,y),
                    "equal_weight_pa":effect[valid].mean()})
    return out


def ranges(arr):
    ok = np.isfinite(arr)
    return {"draws":int(ok.sum()), "central_95":state.cycle.ranges(arr[ok]) if ok.any() else None}


def ratio(a, b):
    return np.divide(a,b,out=np.full_like(a,np.nan,dtype=float),where=b>1.e-12)


def resample(x, g, hit, y):
    """Resample whole years or linked regions and keep the two halves paired."""
    endpoints = g[[0,-1]]
    draws = np.zeros((DRAWS,2,2))
    # Counts and stresses indexed by draw, endpoint, cell, half.
    count = np.empty((DRAWS,2,N,2))
    sums = np.empty_like(count)
    rng = np.random.default_rng(29173)
    for k,group in enumerate(endpoints):
        times, index = np.unique(x.year[group],return_inverse=True)
        code = 2*x.cell[group]+(~hit[group]).astype(int)
        ids = index*(2*N)+code
        copies = rng.multinomial(len(times),np.full(len(times),1./len(times)),DRAWS)
        for dest, amounts in ((count,None),(sums,y[group])):
            by_year = np.bincount(ids,weights=amounts,minlength=2*N*len(times)).reshape(len(times),2*N)
            dest[:,k] = (copies @ by_year).reshape(DRAWS,N,2)
        factor = x.weight[None,:,None]/np.maximum(count[:,k].sum(axis=2,keepdims=True),1.)
        draws[:,k] = ratio((factor*sums[:,k]).sum(axis=1),(factor*count[:,k]).sum(axis=1))
    common = (count>0).all(axis=(1,3))
    pair = (sums/np.maximum(count,1.)).transpose(0,2,1,3)
    a = common*x.weight
    paired_draws = ratio((a*contrast(pair)).sum(axis=1),a.sum(axis=1))
    blocks = state.cycle.bootstrap(x.region,x.weight)
    spatial = np.empty_like(draws)
    for k,group in enumerate(endpoints):
        n = np.bincount(x.cell[group],minlength=N)
        for j,mask in enumerate((hit,~hit)):
            cells = x.cell[group&mask]
            freq = np.bincount(cells,minlength=N)/np.maximum(n,1)
            total = np.bincount(cells,weights=y[group&mask],minlength=N)/np.maximum(n,1)
            spatial[:,k,j] = ratio(blocks @ total,blocks @ freq)
    return {"year":ranges(contrast(draws)), "region":ranges(contrast(spatial)),
            "paired_year":ranges(paired_draws), "median_paired_cells":np.median(common.sum(axis=1)),
            "reinforcing_year":ranges(draws[:,1,0]-draws[:,0,0]),
            "opposing_year":ranges(draws[:,1,1]-draws[:,0,1])}


def shifted_values(x, g, w, rotation):
    """Apply a single calendar rotation per UTC year. Reclassify every event."""
    v = np.empty((rotation.shape[1],2,2))
    for k,era in enumerate((0,-1)):
        ix = np.flatnonzero(g[era])
        slots = rotation[ix]
        aligned = x.alignment[ix[:,None],slots].real>=0.
        stress = x.stress[ix[:,None],slots,0]
        for j,ok in enumerate((aligned,~aligned)):
            v[:,k,j] = ratio(w[era,ix] @ (stress*ok),w[era,ix] @ ok)
    return contrast(v)


def shift_summary(x, definitions, out):
    # Evaluate the same calendar for every sample. Include each usable
    # contrast in the max statistic, even if another sample loses a half.
    rotation = beats.hydro.receivers.rotations(x.year)[:,:DRAWS]
    draws = {}
    for k, (keep,eras) in definitions.items():
        g = groups(x,keep,eras)
        w = np.array([weights(x.cell,mask,x.weight) for mask in g])
        draws[k] = shifted_values(x,g,w,rotation)
    maxima = np.nanmax(abs(np.array(list(draws.values()))),axis=0)
    for k, v in draws.items():
        use = v[np.isfinite(v)]
        actual = out[k]["contrast_pa"]
        out[k]["shift"] = {**ranges(v),"upper_tail":m2.tail(actual,use),
                           "absolute_tail":m2.tail(abs(actual),abs(use)),
                           "samples":len(draws),"max_absolute_tail":m2.tail(abs(actual),maxima)}


def by_alignment(x, w, y):
    # Four equal angular widths, ordered from alignment to anti-alignment.
    band = np.digitize(-x.alignment[:,0].real,[-np.sqrt(.5),0.,np.sqrt(.5)])
    entries = []
    for i in range(4):
        v = w*(band==i)
        if (v.sum(axis=1)<=0.).any():
            entries.append(None)
            continue
        m = means(v,y)
        entries.append({"counts":(v>0).sum(axis=1).tolist(),"means_pa":m.tolist(),
                        "change_pa":m[-1]-m[0]})
    return entries


def regression(x, g, w, y, alignment):
    """Two within-cell slopes. Report their difference over the full alignment range."""
    def estimate(group, wt, controls, drop=None):
        use = group if drop is None else group & (x.region[x.cell]!=drop)
        idx = x.cell[use]
        cov = [alignment[use]]
        if controls:
            fault = x.fault[use]
            cov.extend((x.mw[use],x.depth[use],abs(x.raw[use,0,0])/1000.,
                        abs(x.raw[use,0,1])/1000.,*(fault==i for i in range(3))))
        a = np.column_stack([*cov,y[use]])
        n = np.bincount(idx,minlength=N)
        avg = np.zeros((N,a.shape[1]))
        np.add.at(avg,idx,a)
        a -= (avg/np.maximum(n,1)[:,None])[idx]
        a *= np.sqrt(wt[use,None])
        # Regress both stress and alignment on the remaining covariates.
        r = a[:,[0,-1]]
        if controls:
            other = a[:,1:-1]
            r = r-other @ np.linalg.lstsq(other,r,rcond=None)[0]
        if r[:,0] @ r[:,0]<1.e-10:
            return None
        return (r[:,0] @ r[:,1])/(r[:,0] @ r[:,0])
    def diff(controls,drop=None):
        slopes = [estimate(g[k],w[k],controls,drop) for k in (0,-1)]
        if None in slopes:
            return None
        return 2.*(slopes[1]-slopes[0])
    return {"unadjusted_pa":diff(False), "adjusted_pa":diff(True),
            "omit_region_pa":[diff(True,i) for i in np.unique(x.region)]}


def cohort(x, keep, eras=ERAS, full=False):
    g = groups(x,keep,eras)
    w = np.array([weights(x.cell,mask,x.weight) for mask in g])
    y = x.stress[:,0,0]
    hit = x.alignment[:,0].real>=0.
    a = describe(x,w,hit,y)
    b = describe(x,w,~hit,y)
    all_deep = describe(x,w,np.ones_like(hit),y)
    shallow = groups(x,keep,eras,False)
    low = np.array([weights(x.cell,mask,x.weight) for mask in shallow]) @ y
    gap = w @ y-low
    difference = a["change_pa"]-b["change_pa"]
    pair = paired(x.cell,g,hit,y,x.weight)
    cells = np.arange(N)
    ns = np.array([np.bincount(x.cell[z],minlength=N) for z in g])
    valid = (ns[[0,-1]]>0).all(axis=0)
    cell_avg = np.array([np.bincount(x.cell[z],weights=y[z],minlength=N) for z in g])/np.maximum(ns,1)
    changes = m2.count_changes(cell_avg[:,valid].T)
    result = {"eras":eras,"events":int(g.sum()+shallow.sum()),"deep":int(g.sum()),
              "deep_counts":ns.T.tolist(),"changes":changes,"all":all_deep,"gap_pa":gap.tolist(),
              "gap_change_pa":gap[-1]-gap[0], "reinforcing":a,"opposing":b,
              "contrast_pa":difference, "paired":pair,
              "components_pa":{k:v-b["components_pa"][k] for k,v in a["components_pa"].items()},
              "covariance":{label:{k:v-b["covariance"][label][k] for k,v in data.items()}
                            for label,data in a["covariance"].items()}}
    if full:
        same = (x.alignment.real>=0.) == hit[:,None]
        matched = y-(x.stress[:,:,0]*same).sum(axis=1)/same.sum(axis=1)
        omit = lambda labels: [value(w*(labels[x.cell]!=i),hit,y) for i in np.unique(labels)]
        both = x.stress[:,0,:2].sum(axis=1)
        result.update({"resample":resample(x,g,hit,y),
                       "combined_year":resample(x,g,hit,both)["year"],
                       "clock_year":resample(x,g,hit,x.clock_residual)["year"],
                       "clock_pa":value(w,hit,x.clock_residual),
                       "clock_days":[int(f(x.clock_n[g.any(axis=0)])) for f in (min,max)],
                       "angular_quarters":by_alignment(x,w,y),
                       "regression":regression(x,g,w,y,x.alignment[:,0].real),
                       "binary_regression":regression(x,g,w,y,2.*hit-1.),
                       "omit_cell_pa":omit(cells), "omit_region_pa":omit(x.region),
                       "matched_half_pa":value(w,hit,matched),
                       "astronomical_pa":value(w,x.sky[:,0].real>=0.,y),
                       "equal_events_pa":value(g,hit,y),
                       "equal_cells_pa":value(np.array([weights(x.cell,z,np.ones(N)) for z in g]),hit,y),
                       "s2_contrast_pa":value(w,hit,x.stress[:,0,1]),
                       "combined_contrast_pa":value(w,hit,x.stress[:,0,:2].sum(axis=1)),
                       "unit_contrast":value(w,hit,x.arrow[:,0,0].real)})
    return result


def run():
    x = load()
    cut = (x.mw>=5.)&x.quiet
    previous = (x.mw>=5.5)&x.quiet
    samples = {"original":previous, "expanded":cut,"added":cut&~previous,
               "quiet5":(x.mw>=5.)&x.quiet5,"no_screen":x.mw>=5.,
               "quiet_any":(x.mw>=5.)&x.quiet_any,"free":cut&x.free,
               "inside":cut&(~x.deep|((x.depth>=80.)&(x.depth<=140.))),
               "all_magnitudes":x.quiet, "all_catalog":np.ones(len(cut),bool)}
    for i in range(51,55):
        samples["mw"+str(i)] = (x.mw>=i/10.)&x.quiet
    definitions = {k:(v,ERAS) for k,v in samples.items()}
    definitions["earlier"] = cut,((1977,1999),*ERAS[1:])
    definitions["since_2004"] = cut,((2004,2013),ERAS[-1])
    definitions["since_2004_added"] = cut&~previous,((2004,2013),ERAS[-1])
    detailed = ("original","expanded","added","quiet5","no_screen","all_catalog","since_2004")
    out = {k:cohort(x,v,eras,full=k in detailed) for k,(v,eras) in definitions.items()}
    shift_summary(x,definitions,out)
    old = x.old["split"]["deep"]
    for k in ("all",*HALVES):
        for field in ("counts","means_pa","phase_h","r"):
            if not np.allclose(out["original"][k][field],old[k][field],atol=1.e-6,rtol=0.):
                raise ValueError("failed to replay original split")
    if not np.allclose(out["original"]["gap_pa"],x.old["observed"]["m2"]["gaps_pa"],atol=1.e-6,rtol=0.):
        raise ValueError("gap changed")
    if out["expanded"]["events"]!=out["original"]["events"]+out["added"]["events"]:
        raise ValueError("event sets not complementary")
    return {"plan_sha256":state.sha(PLAN), "beats_sha256":state.sha(PREVIOUS),
            "checks_sha256":state.sha(state.STUDY/"opposition-checks.md"),
            "centers":x.center.tolist(), "weight":x.weight.tolist(), "regions":x.region.tolist(),
            "samples":out, "source_count":len(x.year)}


if __name__ == "__main__":
    print(json.dumps(run(),indent=2,sort_keys=True,allow_nan=False))
