"""Link earthquakes before selecting receivers, then shift connected histories."""
from types import SimpleNamespace

import numpy as np

if __package__:
    from . import loading_opposition as op, loading_magnitude_pairs as pairs
else:
    import loading_opposition as op, loading_magnitude_pairs as pairs


def components(n,earlier,later):
    """Earliest index in the connected component, including transitive ties."""
    parent = np.arange(n)
    def root(i):
        while parent[i]!=i:
            parent[i] = parent[parent[i]]
            i = parent[i]
        return i
    for i,j in zip(earlier,later,strict=True):
        a,b = root(i),root(j)
        parent[max(a,b)] = min(a,b)
    for i in range(n):
        parent[i] = parent[parent[i]]
    return parent


def links(events,ids):
    """Past-neighbor flags and retrospective families have different meanings."""
    index = np.flatnonzero(events[:,4]>=5.)
    time,lat,lon,z,mw = events[index].T
    j = np.searchsorted(index,ids)
    if not np.array_equal(index[j],ids) or np.any(np.diff(time)<=0.):
        raise ValueError("expected distinct ordered Mw 5+ sources")
    radial = pairs.frame(lat,lon)[:,0]
    first = np.searchsorted(time,time-30.)
    size = np.arange(len(time))-first
    b = np.repeat(np.arange(len(time)),size)
    a = np.arange(len(b))-np.repeat(np.cumsum(size)-np.arange(len(time)),size)
    # Pair the preceding 'size' rows with each b. Screen by latitude
    # before the dot product, including an allowance for geocentric latitude.
    use = abs(lat[b]-lat[a])<=2.
    a,b = a[use],b[use]
    km = 6371.*np.arccos(np.clip((radial[a]*radial[b]).sum(axis=1),-1.,1.))
    dz = abs(z[b]-z[a])
    lag = time[b]-time[a]
    wide = (km<=200.)&(lag<=7.)
    compact = (km<=50.)&(dz<=25.)&(lag<=7.)
    month = (km<=100.)&(dz<=40.)
    def prior(mask):
        return np.bincount(b[mask],minlength=len(time))[j]>0
    families = {}
    for name,mask in (("wide",wide),("compact",compact),("month",month)):
        fam = components(len(index),a[mask],b[mask])
        families[name] = index[fam[j]]
    return SimpleNamespace(families=families,quiet5=~prior(wide),quiet=~prior(wide&(mw[a]>=5.5)),
                           compact=prior(compact),month=prior(month))


def family_weights(root,select):
    """Divide one vote among selected events of a family before cell weighting."""
    r,first,inv,count = np.unique(root[select],return_index=True,return_inverse=True,return_counts=True)
    w = np.zeros(len(root))
    w[select] = 1./count[inv]
    earliest = np.zeros(len(root),bool)
    earliest[np.flatnonzero(select)[first]] = True
    stats = {"families":len(r),"repeated":int((count>1).sum()),"largest":int(count.max()),
             "events_in_repeats":int(count[count>1].sum())}
    return w,earliest,stats


def rotations(x,p,root,w,seed=75019):
    """Move a whole family by the same real lag, across year boundaries too."""
    _,inv = np.unique(root,return_inverse=True)
    slots = np.random.default_rng(seed).integers(127,size=(inv.max()+1,op.DRAWS))[inv]
    i = p.ids
    clock = x.shifted[i]
    m2 = clock[:,:,0]*x.cfs[i,0,None]
    s2 = clock[:,:,1]*x.cfs[i,1,None]
    hit = (s2*m2.conj()).real>=0.
    y = m2.real-x.raw[i,:,0].real.mean(axis=1,keepdims=True)
    u = m2.real/abs(m2)
    if not (np.array_equal(hit[:,0],p.hit[:,0]) and np.allclose(y[:,0],p.y[:,0],atol=1.e-7)):
        raise ValueError("clock origin changed")
    def take(v):
        return np.take_along_axis(v,slots,axis=1)
    result = {}
    active = take(hit)
    for key,series in (("pa",y),("projection",u)):
        z = take(series)
        means,observed = [],[]
        for mask,h in ((active,hit[:,0]),(~active,~hit[:,0])):
            means.append(op.ratio(w @ (mask*z),w @ mask))
            observed.append(op.ratio(w @ (h*series[:,0]),w @ h))
        delta = op.contrast(np.stack(means,axis=-1).transpose(1,0,2))
        actual = op.contrast(np.stack(observed,axis=-1))
        result[key] = {"observed":actual,"absolute_tail":op.m2.tail(abs(actual),abs(delta[np.isfinite(delta)])),
                       **op.ranges(delta)}
    return result
