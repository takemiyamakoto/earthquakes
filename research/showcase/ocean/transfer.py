"""Four-frequency traction, pressure and phase tests at the 80 inspected receivers."""
from itertools import product
from types import SimpleNamespace

import numpy as np
from shared import (HERE, RESULTS, PRIOR, CACHE, RAW, DATES, NAMES, HOURS, OMEGA, SEED, DRAWS,
                    as_complex, read, check_inputs, dump, pair, sha)
import records
import spatial
import volume

FIELD = spatial.MAIN+"_field_100"
FLOOR = np.array([100.,50.,50.,50.])
PERMEABILITY = (3e-18,3e-17,3e-16)


def local_response(w, k, L=1., viscosity=.001, storage=3e-10):
    """Uniform harmonic source between drained walls ±L. exp(+iωt)."""
    if k<=0 or L<0 or viscosity<=0 or storage<=0 or np.any(w<0):
        raise ValueError("nonphysical hydraulic parameters")
    D = k/(viscosity*storage)
    decay = np.exp(-(1+1j)*L*np.sqrt(w/(2*D)))
    return 1-2*decay/(1+decay**2)


def resolve(sigma, planes, plane=None, law="host", k=3e-17):
    """Tensile change and shear in the observed slip direction, both in Pa."""
    n = planes[:,:,[2,1,0]]*np.array([1.,1.,-1.])
    block = np.einsum("nai,nijw,nbj->nabw",n,sigma,n)
    normal = ((block[:,0,0]+block[:,1,1])/2 if plane is None else block[:,plane,plane])
    shear = block[:,0,1]
    mean = np.trace(sigma,axis1=1,axis2=2)/3
    ph = -.5*mean
    if law=="host":
        pressure = ph
    elif law=="dry":
        pressure = np.zeros_like(mean)
    elif law in ("local","normal"):
        pu = -.8*mean if law=="local" else -normal
        pressure = ph + local_response(OMEGA,k)*(pu-ph)
    else:
        raise ValueError("unknown pressure law")
    unclamp = normal+pressure
    return shear+.6*unclamp, pressure, unclamp


def receivers():
    panel = volume.panel()
    dates = np.array([r["date"] for r in panel])
    center = np.array([int(np.floor(r["lat"]+.5)) for r in panel])
    years = np.array([r["year"] for r in panel])
    time = np.array([r["time"] for r in panel])
    planes = np.array([r["planes"] for r in panel])
    clock = records.nodal(time)
    prior = as_complex(np.array([r["times"][0] for r in panel]).reshape(-1,2,2))
    if not np.allclose(clock[:,:2],prior,rtol=0,atol=1e-9):
        raise ValueError("clock mismatch")
    labels = {r["center"][0]: r["weight"] for r in read(PRIOR/"beats-results.json")["cells"]
              if r["center"][1]==127}
    weight = np.array([labels[k] for k in center])
    cases = np.isin(dates,DATES[2:])
    if len(dates)!=80 or cases.sum()!=5 or not all(np.count_nonzero(dates==d)==1 for d in DATES):
        raise ValueError("wrong events")
    base = as_complex([r["base"] for r in read(RAW/"east.json")["targets"]])
    hit = phase(base*clock[:,:2])
    return SimpleNamespace(center=center,year=years,clock=clock,weight=weight,planes=planes,
                           date=dates,cases=cases,hit=hit,base=base)


def phase(z):
    return (z[:,0]*z[:,1].conj()).real>=0.


def vectors(x):
    norm = abs(x)
    return np.divide(x,norm,out=np.zeros_like(x,dtype=complex),where=norm>0)


def weights(p,mask):
    """Fixed cell shares within each endpoint before restricting to tidal halves."""
    mask = np.atleast_2d(mask)
    w = np.zeros_like(mask,dtype=float)
    for cell in (2,6):
        j = p.center==cell
        w[:,j] = mask[:,j]*p.weight[j]/np.maximum(1,mask[:,j].sum(axis=1,keepdims=True))
    return w


def contrast(p,z,keep,hit):
    y = vectors(z[:,0]).real
    means = []
    for era in (p.year<2000,p.year>=2014):
        w = weights(p,keep&era)
        for h in (hit,~hit):
            wh = w*h
            if wh.sum()==0:
                return None
            means.append(float((wh*y).sum()/wh.sum()))
    return (means[2]-means[0])-(means[3]-means[1])


def diagnostics(p,c,reference):
    z = c*p.clock[:,:c.shape[1]]
    hit = phase(z)
    valid = (abs(c[:,:2])>=FLOOR[:2]).all(axis=1)&(abs(reference[:,:2])>=FLOOR[:2]).all(axis=1)
    out = dict(changed=int((hit!=p.hit).sum()),five_mean=vectors(z[p.cases,0]).real.mean(),
               five_still_opposing=int((~hit&p.cases).sum()),stable=int(valid.sum()))
    for name,keep in [("south",p.center==2),("north",p.center==6),("both",p.center!=0)]:
        out[name] = contrast(p,z,keep,hit)
    out["both_old_labels"] = contrast(p,z,p.center!=0,p.hit)
    out["both_supported"] = contrast(p,z,valid,hit)
    return out


def discrepancy(a,b):
    ok = (abs(a)>=FLOOR)&(abs(b)>=FLOOR)
    deg = np.abs(np.angle(a*b.conj(),deg=True))
    return dict(relative_rms=np.linalg.norm(a-b,axis=0)/np.linalg.norm(b,axis=0),
                supported=ok.sum(axis=0),
                median_deg=[np.median(x[y]) if y.any() else None for x,y in zip(deg.T,ok.T)],
                max_deg=np.where(ok,deg,0).max(axis=0))


def rotation_target(p,c,group):
    """Bootstrap endpoint mean unit phasors with shared calendar draws across waves."""
    rng = np.random.default_rng(SEED)
    mask = group[:,None]&(abs(c)>=FLOOR)
    vectors_at_t = vectors(p.clock*c)
    means,summary = [],[]
    stable = np.ones(4,bool)
    for years in [np.arange(1990,2000),np.arange(2014,2026)]:
        count = rng.multinomial(len(years),np.full(len(years),1/len(years)),DRAWS)
        draws = count @ (years[:,None]==p.year).astype(int)
        mult = np.vstack([np.isin(p.year,years),draws])
        w = np.stack([weights(p,mult*(abs(c[:,j])>=FLOOR[j])) for j in range(4)],axis=-1)
        w *= mask
        total = w.sum(axis=1)
        v = np.einsum("dek,ek->dk",w,vectors_at_t)
        mean = np.divide(v,total,out=np.zeros_like(v),where=total>0)
        means.append(mean)
        dot = (mean*vectors(mean[0]).conj()).real
        # Missing groups count against resolution. Projection of a resampled
        # mean onto its point direction must stay positive in ≥97.5% of draws.
        fraction = (dot[1:]>0).mean(axis=0)
        stable &= fraction>=.975
        summary.append(dict(n=(w[0]>0).sum(axis=0),r=abs(mean[0]),
                            positive_projection_fraction=fraction,
                            unsupported=(total[1:]==0).sum(axis=0)))
    z = means[1]*means[0].conj()
    angle = np.angle(z[0])
    spread = np.angle(z[1:]*z[0].conj())
    limits = np.stack([np.quantile(x[abs(s)>0],[.025,.975]) for x,s in zip(spread.T,z[1:].T)])
    stable &= (limits[:,1]-limits[:,0])<np.pi
    def reported(values):
        return [x if eligible else None for x,eligible in zip(values,stable)]
    report = dict(endpoints=summary,resolved=stable,rotation_h=reported(angle*HOURS/(2*np.pi)),
                  unwrapped_95_h=reported((angle[:,None]+limits)*HOURS[:,None]/(2*np.pi)))
    return SimpleNamespace(group=group,report=report,stable=stable,angle=angle,limits=limits,mask=mask)


def simultaneous(p,early,late,target):
    """Fixed receivers. A peak moved forward by the transfer maps backward in the old clock."""
    stable = (abs(early)>=FLOOR)&(abs(late)>=FLOOR)
    inside = target.group[:,None]&stable
    predicted = vectors(early*late.conj())
    end = []
    for era in (p.year<2000,p.year>=2014):
        w = np.stack([weights(p,era&v)[0] for v in stable.T],axis=1)*inside
        end.append(w/np.maximum(1.e-15,w.sum(axis=0)))
    v = ((end[0]+end[1])*.5*predicted).sum(axis=0)
    err = np.angle(v*np.exp(-1j*target.angle))
    resolved = target.stable
    endpoint = ((p.year<2000)|(p.year>=2014))[:,None]
    same = np.array_equal(inside&endpoint,target.mask&endpoint)
    score = None
    if same and resolved.sum()>=2:
        score = bool(((err>=target.limits[:,0])&(err<=target.limits[:,1]))[resolved].all())
    return dict(shift_minutes=np.angle(v)*HOURS*30/np.pi,resultant=abs(v),
                same_support=same,compatible=score)


def fields(p,gauges):
    out,diag,ocean = {},{},{}
    for center,case in product([2,6],["slab","crust","double","fine"]):
        stem = f"vol-{center}-{case}"
        meta = read(CACHE/(stem+".json"))
        if meta["solver"]!=sha(HERE/"volume.py") or meta["water"]!=sha(HERE/"spatial.py"):
            raise ValueError("solver has changed, rerun volume.py")
        diag[stem] = meta["diagnostics"]
        if case=="slab":
            tests = meta["ocean"]
            code = records.COAST[center][1]
            observed = as_complex(gauges["stations"][code]["last_year"]["held_phasor_m"])
            for v in tests.values():
                for source in ["model","atlas"]:
                    value = as_complex(v.pop("station_"+source))
                    v[source+"_complex_error_m"] = abs(value-observed)
                    v[source+"_phase_error_deg"] = np.angle(value*observed.conj(),deg=True)
                    v[source+"_amplitude_error_m"] = abs(value)-abs(observed)
            ocean[str(center)] = tests
        with np.load(CACHE/(stem+".npz")) as src:
            for k,block in src.items():
                name = k if case=="slab" else f"{case}_{k}"
                if name not in out:
                    out[name] = np.full((3,80,3,3,4),np.nan,complex)
                out[name][:,p.center==center] = block
    if not all(np.isfinite(z).all() for z in out.values()):
        raise ValueError("missing stress")
    return out,diag,ocean


def scenarios(p,stress,gauges):
    c = {key:resolve(x[1],p.planes)[0] for key,x in stress.items()}
    inner = c.pop("inner_only")
    ref = c[FIELD]
    support = {}
    for law in ("local","normal","dry"):
        for k in PERMEABILITY if law!="dry" else [None]:
            name = f"{law}_{k:g}" if k else law
            z,pressure,unclamp = resolve(stress[FIELD][1],p.planes,law=law,k=k)
            c[name] = z
            support[name] = dict(median_pressure_pa=np.median(abs(pressure),axis=0),
                                 median_effective_unclamping_pa=np.median(abs(unclamp),axis=0),
                                 local_fraction=pair(local_response(OMEGA,k)) if k else None)
    samples = []
    for delta,plane in product((-1,0,1),(0,1)):
        x = stress[FIELD][1+delta]
        z = resolve(x,p.planes,plane)[0]
        c[f"depth_{10*delta}_plane_{plane+1}"] = z
        samples.append(z)
    c["geometry_mean"] = np.mean(samples,axis=0)
    for name in ("coast_m","coast_over_reference","reference_m"):
        changes = {code:as_complex(site["changes"][name]["ratio"])
                   for code,site in gauges["paired"].items()}
        ratio = np.stack([changes[str(j)] for j in p.center])
        for offset in (-12,0,12) if name!="reference_m" else [0]:
            r = ratio*np.exp(-1j*OMEGA*offset*60)
            c[f"pressure_{name}_{offset}min"] = (ref*r if name=="reference_m"
                                                  else ref+inner*(r-1))
    return c,support


def compare():
    out = check_inputs()
    p = receivers()
    gauges = read(RESULTS/"gauge-results.json")
    if not all(gauges[k]==v for k,v in out.items()):
        raise ValueError("gauge reference changed")
    stress,diag,ocean = fields(p,gauges)
    c,support = scenarios(p,stress,gauges)
    main = c[FIELD]
    source = read(RAW/"east-fem.json")
    old = as_complex(source["coefficients"]["slab"])
    max_diff = abs(c["atlas"][:,:2]-old).max()
    if max_diff>.001:
        raise ValueError(f"slab disagreement {max_diff:g} Pa")
    actual = diagnostics(p,p.base,p.base)
    prior = read(PRIOR/"east-results.json")
    for key in ("north","south","both"):
        if abs(actual[key]-prior["history"][key]["projection"])>1e-8:
            raise ValueError("original comparison changed")
    # Reproduce the previous threshold comparison on its own pair of inputs.
    prior_mask = ((abs(p.base)>=FLOOR[:2])&(abs(old)>=FLOOR[:2])).all(axis=1)
    if prior_mask.sum()!=78:
        raise ValueError("prior support differs")
    historical = dict(n=int(prior_mask.sum()),
        old=contrast(p,p.base*p.clock[:,:2],prior_mask,p.hit),
        slab=contrast(p,old*p.clock[:,:2],prior_mask,phase(old*p.clock[:,:2])))
    comparisons = {}
    for name,value in c.items():
        row = diagnostics(p,value,main)
        if "_field_" in name:
            disk = c[name.replace("_field_","_disk_")]
            row["relative_to_disk"] = discrepancy(value,disk)
        row["relative_to_primary"] = discrepancy(value,main)
        if name.startswith("pressure_"):
            # Distinguish a changed ocean only after 2013 from a change in
            # the assumed reference field for both eras.
            shifted = np.where((p.year>=2014)[:,None],value,main)
            q = diagnostics(p,shifted,main)
            row["changed_after_2013"] = {k:q[k] for k in ("both","north","south","changed")}
        if name in support:
            support[name]["new_half_dates"] = p.date[phase(value*p.clock)!=p.hit].tolist()
        comparisons[name] = row
    groups = {}
    for key,group in [("all",p.center!=0),("opposing",~p.hit)]:
        target = rotation_target(p,main,group)
        changes = {name:simultaneous(p,main,v,target) for name,v in c.items()}
        groups[key] = dict(target=target.report,scenarios=changes)
    # A benchmark for propagation directly from the seafloor even at the
    # highest reference diffusivity, through a conservative 50 km column.
    bounds = {str(d):dict(skin_m=np.sqrt(2*d/OMEGA),log10_fraction=-5.e4*np.sqrt(OMEGA/(2*d))/np.log(10))
              for d in [.001,.01,.1,1.,10.]}
    details = {}
    for day in DATES:
        idx = (p.date==day)
        by_day = {}
        for name in ["atlas",FIELD,"w3_d18_disk_100","maxwell_fast","local_3e-17",
                     "pressure_coast_over_reference_0min","geometry_mean"]:
            z = c[name][idx][0]
            ok = abs(z)>=FLOOR
            shift = np.angle(z*main[idx][0].conj(),deg=True)
            by_day[name] = dict(m2_cosine=float(vectors(z*p.clock[idx][0])[0].real) if ok[0] else None,
                                phase_change_deg=[d if use else None for d,use in
                                                  zip(shift,ok&(abs(main[idx][0])>=FLOOR))])
        details[day] = by_day
    out.update(order=NAMES,details=details,finite_elements=diag,atlas_prior_max_abs_pa=max_diff,
               gauge_results_sha256=sha(RESULTS/"gauge-results.json"),ocean=ocean,
               prior=actual,prior_common_support=historical,scenarios=comparisons,simultaneous=groups,hydraulic=support,
               deep_boundary=bounds)
    dump(RESULTS/"stress-results.json",out)


if __name__=="__main__":
    compare()
