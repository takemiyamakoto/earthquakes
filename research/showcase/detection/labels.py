"""Retrospective M4 reporting sensitivity. Never a feature or earthquake imputation."""
from datetime import datetime
from itertools import product
import json
import numpy as np

from archive import ROOT, HERE, CACHE, EVENTS, save, sha, verify_plan, catalog
from scripts import loading_east as east, loading_east_checks as checks

m = east.m
cov = m.cov
DRAWS = 4096
CENTERS = np.array([[2.,127.],[6.,127.]])
YEARS = ((1990,1999),(2000,2013),(2014,2025))
BANDS = ((4.,4.4),(4.4,4.75))


def km(a, b):
    return 6371.*np.arccos(np.clip((a*b).sum(axis=-1), -1., 1.))


def colocated_lag(records, queries, days=30.):
    """Lag since M5.5+ within 200 km, excluding the source itself."""
    data = records[records[:,4]>=5.5]
    orient = cov.frame(*data[:,1:3].T)[:,0]
    target = cov.frame(*queries[:,1:3].T)[:,0]
    lag = np.full(len(queries), np.inf)
    for i,t in enumerate(queries[:,0]):
        a,b = np.searchsorted(data[:,0],[t-days,t])
        close = km(orient[a:b], target[i])<=200.
        if close.any():
            lag[i] = t-data[a:b,0][close][-1]
    return lag


def relative_reporting(small, large, lo, hi, b=1.):
    """Counterfactual capture fraction under a fixed size law and complete reference."""
    factor = 10.**(b*(4.8-lo))-10.**(b*(4.8-hi))
    return np.divide(small, large*factor, out=np.full(np.shape(large),np.nan), where=large>0)


def audit_reporting(records):
    r = records[(records[:,3]>70.)&(records[:,3]<=150.)]
    site,dist = cov.nearest(*r[:,1:3].T,CENTERS)
    site,r = site[dist<=350],r[dist<=350]
    lag = colocated_lag(records,r)
    hours = east.network.solar_hours(r[:,0],r[:,2])
    year = r[:,0].astype("datetime64[D]").astype("datetime64[Y]").astype(int)+1970
    rng = np.random.default_rng(914119)
    masks = dict(all=np.ones(len(r),bool),south=site==0,north=site==1,
                 shallower=r[:,3]<=100,deeper=r[:,3]>100,day=(hours>=6)&(hours<18),
                 night=(hours<6)|(hours>=18),hours24=lag<=1,
                 days2_7=(lag>1)&(lag<=7),after7=lag>7)
    outputs=[]
    scenarios={}
    for a,b in YEARS:
        times = np.arange(a,b+1)
        era = (year>=a)&(year<=b)
        boot = rng.integers(0,len(times),size=(1999,len(times)))
        hist = np.stack([np.bincount(ids,minlength=len(times)) for ids in boot])
        bands = [(r[:,4]>=lo)&(r[:,4]<hi) for lo,hi in BANDS]+[r[:,4]>=4.8]
        def summary(mask):
            rows = [np.bincount(year[v&mask&era]-a,minlength=len(times)) for v in bands]
            observed = np.array(rows).sum(axis=1)
            sim = np.array(rows) @ hist.T
            table=[]
            for i,(lo,hi) in enumerate(BANDS):
                q = relative_reporting(sim[i],sim[2],lo,hi)
                ok = q[np.isfinite(q)]
                ratios = [float(relative_reporting(observed[i],observed[2],lo,hi,v))
                          if observed[2] else None for v in (.8,1.,1.2)]
                table.append(dict(b08_10_12=ratios,n_supported=len(ok),
                                  b10_95=np.percentile(ok,[2.5,97.5]).tolist() if len(ok) else None))
            return dict(counts=observed.tolist(),bands=table)
        marginal = {name:summary(mask) for name,mask in masks.items()}
        joint = {}
        for st,z,h,l in product(('south','north'), ('shallower','deeper'), ('day','night'),
                                ('hours24','days2_7','after7')):
            mask = masks[st]&masks[z]&masks[h]&masks[l]
            stats = summary(mask)
            joint['_'.join((st,z,h,l))] = stats['counts']
        outputs.append(dict(start=a,end=b,marginal=marginal,joint=joint))
        n = marginal["all"]["counts"]
        for v in (.8,1.,1.2):
            # No credit for undetected M4s if observed small/large exceeds the model.
            q = min(1.,float(relative_reporting(n[0]+n[1],n[2],4.,4.75,v)))
            if not q>0.:
                raise ValueError("unsupported reporting scenario")
            scenarios.setdefault(f"size_b{v}",[]).append(q)
    return outputs,scenarios


def error_scales(row):
    old = row['time'][:4] < '2014'
    def field(key, fallback):
        return float(row[key]) if row[key] and float(row[key])>0 else fallback
    return np.array([2./86400.,field('horizontalError',15 if old else 10),
                     field('depthError',20 if old else 10), field('magError',.2 if old else .12)])


def jitter(rows, sigma, normals):
    """Use reported horizontal error as RMS horizontal radius, independent isotropic errors."""
    result = np.broadcast_to(rows,normals.shape).copy()
    result[:,:,0] += normals[:,:,0]*sigma[:,0]
    angular = np.degrees(sigma[:,1]/(np.sqrt(2)*6371.))
    result[:,:,1] += normals[:,:,1]*angular
    result[:,:,2] += normals[:,:,2]*angular/np.cos(np.deg2rad(rows[:,1]))
    result[:,:,3:] += normals[:,:,3:]*sigma[:,2:]
    return result


def close(earlier, later):
    dt = later[:,:,0]-earlier[:,:,0]
    av = cov.frame(*earlier[:,:,1:3].reshape(-1,2).T)[:,0]
    bv = cov.frame(*later[:,:,1:3].reshape(-1,2).T)[:,0]
    return ((dt>10./1440)&(dt<=7.)&(earlier[:,:,4]>=4.)&(earlier[:,:,4]<4.75)
            &(abs(earlier[:,:,3]-later[:,:,3])<=25.)&(km(av,bv).reshape(dt.shape)<=50.))


def raw_metadata(records,ids):
    date = records[ids,0].astype('datetime64[D]').astype('datetime64[M]').astype(int)
    quarters = sorted({(1970+int(t//12),1+int(t%12//3)) for t in date})
    index = {east.network.key(*records[i]):i for i in ids}
    rows = {}
    for row in catalog(quarters):
        if not row['depth'] or not row['time'][:4]<'2026':
            continue
        t = datetime.fromisoformat(row['time']).timestamp()/86400.
        key = east.network.key(t,*[float(row[k]) for k in ('latitude','longitude','depth','mag')])
        if key in index:
            rows[index[key]]=row
    if len(rows)!=len(ids):
        raise ValueError("incomplete raw quality match")
    return rows


def candidates(records, targets, origins):
    cand = set()
    # Include near misses in space, time, depth and magnitude. Origins differ from centroids.
    for centers in (targets,origins):
        for j,(t,y,x,*_) in enumerate(centers):
            a,b = np.searchsorted(records[:,0],[t-7.-120./86400.,t-480./86400.])
            anchor = cov.frame(np.array([y]),np.array([x]))[0,0]
            site = cov.frame(*records[a:b,1:3].T)[:,0]
            for i in np.flatnonzero(km(site,anchor)<=350.):
                cand.add((j,int(a+i)))
    return np.array(sorted(cand),int).T


def background(records,targets,sites,eras):
    """Paired earlier-week counts for a probabilistic missing-neighbor scenario."""
    edges = m.windows.edges(records,targets)
    counts = m.windows.counts(edges,(edges.m>=4.)&(edges.m<4.75))[:,1:]
    rng = np.random.default_rng(914118+10)
    rates = np.zeros((DRAWS,len(targets)))
    out=[]
    for site,era in product([8,10],range(3)):
        use = (sites==site)&(eras==era)
        n = counts[use&edges.valid]
        if not n.size:
            raise ValueError("no matched earlier weeks")
        # Jeffreys prior on recorded background intensity per receiver-week.
        rates[:,use] = rng.gamma(n.sum()+.5,1./n.size,size=(DRAWS,1))
        out.append(dict(site=2 if site==8 else 6,era=era,events=int(n.sum()),weeks=n.size,
                        incomplete=int((use&~edges.valid).sum())))
    return out,rates


def finite_summary(x):
    z = x[np.isfinite(x)]
    return dict(draws=len(z),mean=float(z.mean()),p025_50_975=np.percentile(z,[2.5,50,97.5]).tolist())


def run():
    plan = verify_plan()
    x,p,r,edges,both,five = east.inputs()
    local = np.flatnonzero(both)
    ids = p.ids[local]
    targets = np.column_stack([x.time,x.lat,x.lon,x.depth,x.mw])[ids]
    indices,amb = checks.match(targets[:,:4],r)
    if len(local)!=80 or amb or (indices<0).any():
        raise ValueError("unsupported origin matches")
    origins = r[indices]
    j,src = candidates(r,targets,origins)
    unique,inv = np.unique(np.r_[indices,src],return_inverse=True)
    idx,k = inv[:len(indices)],inv[len(indices):]
    meta = raw_metadata(r,unique)
    sigma = np.array([error_scales(meta[i]) for i in unique])
    observed = m.windows.masks(edges)['small'][both]
    base = east.measure(p,both)['cosine']
    if int(observed.sum())!=8 or abs(base-.06839403865788343)>1e-9:
        raise ValueError("local baseline mismatch")
    cases = {label:int(np.flatnonzero(np.array([meta[i]['id'] for i in indices])==uid)[0])
             for label,uid in EVENTS.items() if not label.islower()}
    reporting,scenarios = audit_reporting(r)
    history,rates = background(r,targets,p.cell[both],p.era[both])
    scenarios.update(fixed50=[.5]*3,fixed90=[.9]*3)
    rng=np.random.default_rng(914118)
    normals=rng.standard_normal((DRAWS,len(unique),5))
    missing=rng.random((DRAWS,len(ids)))
    def summary(labels):
        keep = np.zeros((len(labels),len(both)),bool)
        keep[:,local] = ~labels
        contrast = m.c.contrasts(m.c.means(p,keep))[:,1]
        probs = labels.mean(axis=0)
        return dict(expected_n=finite_summary(labels.sum(axis=1)),
                    expected_five=finite_summary(labels[:,five[both]].sum(axis=1)),
                    p_all_five=float(labels[:,five[both]].all(axis=1).mean()),
                    case_support={name:float(probs[ix]) for name,ix in cases.items()},
                    contrast=finite_summary(contrast),paired_change=finite_summary(contrast-base),
                    per_target_probability=probs.tolist())
    def simulate(use_orig,scale):
        sim = jitter(r[unique],sigma*scale,normals if scale else normals[:1])
        labels = np.zeros((len(sim),len(ids)),bool)
        # One draw per distinct source, even when it enters several windows.
        for a in range(0,len(j),30):
            ix = slice(a,a+30)
            receivers = sim[:,idx[j[ix]]] if use_orig else np.broadcast_to(targets[j[ix]],(len(sim),len(j[ix]),5))
            pair = close(sim[:,k[ix]],receivers)
            for pos,receiver in enumerate(j[ix]):
                labels[:,receiver] |= pair[:,pos]
        return labels
    out = {}
    for name,orig in [('centroid',False),('origin',True)]:
        for scale in (0,1,2):
            labels = simulate(orig,scale)
            if scale==0:
                if (not orig and not np.array_equal(labels[0],observed)) or (orig and labels.sum()!=7):
                    raise ValueError("deterministic neighbor count changed")
            out[f"{name}_{scale}"] = summary(labels)
            if scale==1:
                for key,q in scenarios.items():
                    prob = np.asarray(q)[p.era[both]]
                    latent = missing < -np.expm1(-rates*(1./prob-1.))
                    out[f"{name}_1_{key}"] = summary(labels|latent)
    return dict(plan=plan,seed=914118,n_draws=DRAWS,coverage=reporting,
                raw_sources=len(unique),candidate_pairs=len(j),
                fallback_n={key:sum(not row[key] or float(row[key])<=0 for row in meta.values())
                            for key in ('horizontalError','depthError','magError')},
                reference=base,matched_control_weeks=history,scenarios=scenarios,
                target_ids=[meta[i]['id'] for i in indices],estimates=out,
                source_manifest=sha((ROOT/'data/sources.json').read_bytes()))


if __name__=="__main__":
    save(CACHE/'labels.json',run())
