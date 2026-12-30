"""Retrospective rolling point-process model, independent of tidal phase.

Times are in UTC days and distances in km. H is the intensity from prior
sources per unit productivity, in equivalent counts per cell per day.
"""
from math import erf
from types import SimpleNamespace

import numpy as np

KM = np.pi*6371./180.
START = 1977
YEARS = np.arange(START,2026)
BOUND = np.array([np.datetime64(str(y)+"-01-01").astype(int) for y in range(START,2027)])


def cells(events,centers):
    t,lat,lon,z,m = events.T
    point = np.column_stack([np.floor(lat+.5),(np.floor(lon+.5)+180.)%360.-180.])
    out = np.full(len(t),-1)
    valid = (t>=BOUND[0])&(t<BOUND[-1])&(m>=5.)&(z>70.)&(z<=150.)
    for j,c in enumerate(centers):
        out[valid & (point==c).all(axis=1)] = j
    return out


def omori(dt,c=.02,p=1.1,days=365.):
    """Density on (0,days] and its integral up to dt, handling p=1."""
    u = np.clip(dt,0.,days)
    def integral(t):
        if p==1.:
            return np.log1p(t/c)
        return c**(1.-p)*np.expm1((1.-p)*np.log1p(t/c))/(1.-p)
    total = integral(days)
    return np.where((dt>0.)&(dt<=days),(u+c)**-p/total,0.),integral(u)/total


def mass(offset,half,sigma):
    """Gaussian probability in a box centered at the origin."""
    def f(v):
        return np.fromiter(map(erf,v),float,len(v))
    return .5*(f((half-offset)/(np.sqrt(2.)*sigma))-f((-half-offset)/(np.sqrt(2.)*sigma)))


def coordinates(events,center):
    lat,lon = center
    east = KM*np.cos(np.radians(lat))
    return np.column_stack([KM*(events[:,1]-lat),east*((events[:,2]-lon+180.)%360.-180.),
                            events[:,3]-110.]),np.array([KM*.5,east*.5,40.])


def fields(events,centers,scale=1.,threshold=5.,average=False,c=.02,p=1.1,days=365.):
    """Event intensities and exact exposure of all sources in each cell-year."""
    cid = cells(events,centers)
    ids = np.flatnonzero(cid>=0)
    times = events[ids,0]
    annual = np.zeros((len(YEARS),len(centers)))
    value = np.zeros(len(ids))
    recent = np.zeros_like(value)
    sources = events[events[:,4]>=threshold]
    size = sources[:,4]-5.
    width = 15.*scale*10.**(.25*size)
    sd = np.column_stack([width,width,np.full(len(width),15.*scale)])
    for j,center in enumerate(centers):
        pos,half = coordinates(sources,center)
        near = np.all(abs(pos)<=half+8.*sd,axis=1)
        sigma = sd[near]
        pos = pos[near]
        t = sources[near,0]
        productivity = 10.**(.7*size[near])
        prob = np.prod([mass(x,h,s) for x,h,s in zip(pos.T,half,sigma.T,strict=True)],axis=0)
        # Integrate the same process even in years with no targets.
        _,cum = omori(BOUND[:,None]-t,c,p,days)
        annual[:,j] = np.diff(cum,axis=0) @ (prob*productivity)
        use = cid[ids]==j
        dt = times[use,None]-t
        decay,_ = omori(dt,c,p,days)
        if average:
            spatial = prob
        else:
            target,_ = coordinates(events[ids[use]],center)
            r2 = (((target[:,None]-pos)/sigma)**2).sum(axis=2)
            # Convert a normalized density per cubic km to the intensity
            # scale of a uniform cell. Volume cancels in the log ratio.
            volume = np.prod(2.*half)
            spatial = volume*np.exp(-.5*r2)/((2.*np.pi)**1.5*np.prod(sigma,axis=1))
        contribution = decay*spatial*productivity
        value[use] = contribution.sum(axis=1)
        recent[use] = (contribution*(dt<=7.)).sum(axis=1)
    return SimpleNamespace(ids=ids,cell=cid[ids],year=YEARS[np.searchsorted(BOUND,times,side="right")-1],
                           history=value,recent=recent,exposure=annual)


def estimate(cell,h,days,exposure):
    """EM for shared productivity and background by cell with weak smoothing."""
    n = np.bincount(cell,minlength=len(exposure))
    base = (n+.5)/(days+365.25)
    mu = base.copy()
    k = .05
    for _ in range(2000):
        z = k*h/(mu[cell]+k*h)
        bg = (np.bincount(cell,weights=1.-z,minlength=len(mu))+.5)/(days+365.25)
        # A half pseudo-count with ten units of source exposure.
        new = (z.sum()+.5)/(exposure.sum()+10.)
        if max(abs(k-new),np.max(abs(mu-bg)))<1.e-11:
            return base,bg,new
        k,mu = new,bg
    raise ValueError("rolling fit failed to converge")


def rolling(v):
    """Fix parameters each January, update history after each earthquake."""
    prob = np.zeros(len(v.ids))
    week = np.zeros(len(v.ids))
    rows = []
    for year in range(1986,2026):
        end = year-START
        first = end-9
        train = (v.year<year)&(v.year>=year-9)
        base,mu,k = estimate(v.cell[train],v.history[train],BOUND[end]-BOUND[first],
                             v.exposure[first:end].sum(axis=0))
        use = v.year==year
        cell = v.cell[use]
        intensity = mu[cell]+k*v.history[use]
        prob[use] = k*v.history[use]/intensity
        week[use] = k*v.recent[use]/intensity
        span = BOUND[end+1]-BOUND[end]
        predicted = mu*span+k*v.exposure[end]
        ll = np.bincount(cell,weights=np.log(intensity/base[cell]),minlength=len(mu))
        rows.append({"year":year,"n":len(cell),"k":k,"log_ratio":float(ll.sum()),
                     "baseline":float(base.sum()*span),"integral":float(predicted.sum()),
                     "gain_by_cell":(ll-predicted+base*span).tolist()})
    total = sum(r["n"] for r in rows)
    gain = np.sum([r["gain_by_cell"] for r in rows],axis=0)
    summary = {"events":total,"gain_nats":gain.sum()/total,"gain_by_cell":gain.tolist(),
               "years_improved":sum(sum(r["gain_by_cell"])>0 for r in rows),
               "cells_improved":int((gain>0.).sum()),"k_min":min(r["k"] for r in rows),
               "k_max":max(r["k"] for r in rows),"k_median":float(np.median([r["k"] for r in rows])),
               "by_year":rows}
    return prob,week,summary
