"""Composition of the eleven-cell sample, independent of the timing fit."""
import numpy as np

if __package__:
    from . import loading_opposition as op
else:
    import loading_opposition as op


def flatten(t):
    """The usual dot product now equals the Frobenius inner product."""
    return t[:,[0,1,2,0,0,1],[0,1,2,1,2,2]]*np.sqrt([1,1,1,2,2,2])


def orientation(planes):
    if not np.allclose(planes @ planes.transpose(0,2,1),np.eye(2),rtol=0.,atol=1.e-8):
        raise ValueError("unexpected nodal planes")
    outer = planes[:,0,:,None]*planes[:,1,None,:]
    signed = (outer+outer.transpose(0,2,1))/np.sqrt(2.)
    span = planes.transpose(0,2,1) @ planes
    # Remove the constant isotropic part. Preserve both senses of slip.
    return flatten(signed),flatten(span-2.*np.eye(3)/3.)


def position(lat,lon,depth,centers):
    north = lat-centers[:,0]
    east = ((lon-centers[:,1]+180.)%360.-180.)*np.cos(np.radians(centers[:,0]))
    return np.column_stack([north/.5,east/.5,(depth-110.)/40.])


def outcomes(p,normal):
    # Pa and unit-phase projection. T follows by subtraction because the
    # target retains the previous friction weight on effective tension.
    return np.column_stack([p.y[:,0],p.u[:,0].real,normal[:,0]])


def terms(values):
    return dict(pa=values[0],projection=values[1],normal_pa=values[2],shear_pa=values[0]-values[2])


def mean_contrast(p,y,w):
    w = op.split_weights(w,p.hit[:,0])
    weights = w/w.sum(axis=-1,keepdims=True)
    return np.array([op.contrast(weights @ v) for v in y.T])


def refit_mix(p,controls,y,count):
    """Remove common within-stratum trends. Rebuild support on each draw."""
    cell = p.cell
    key = 6*cell + 2*p.era + (~p.hit[:,0]).astype(int)
    n = np.bincount(key,weights=count,minlength=6*op.N)
    mass = n.reshape(op.N,3,2)
    ok = (mass[:,[0,-1],:]>0.).all(axis=(1,2))
    if not ok.any():
        return None
    # A separate intercept for every cell x era x half, with common
    # slopes learned only from variation around those intercepts.
    v = np.column_stack([y,controls])
    mu = np.zeros((6*op.N,v.shape[1]))
    np.add.at(mu,key,count[:,None]*v)
    mu /= np.maximum(n[:,None],1.)
    w = count*p.weight[cell]/np.maximum(mass.sum(axis=2)[cell,p.era],1.)
    residual = np.sqrt(w[:,None])*(v-mu[key])
    changes = mu.reshape(op.N,3,2,-1)[:,-1]-mu.reshape(op.N,3,2,-1)[:,0]
    # For any fixed common distribution in a cell, its predicted slope
    # term cancels from the four means. Only the departures remain.
    delta = changes[:,0]-changes[:,1]
    rows = []
    for k in (0,3,controls.shape[1]-1,controls.shape[1]):
        slopes = np.linalg.lstsq(residual[:,3:3+k],residual[:,:3],rcond=None)[0]
        adjusted = delta[:,:3]-delta[:,3:3+k] @ slopes
        rows.append(np.average(adjusted[ok],axis=0,weights=p.weight[ok]))
    return int(ok.sum()),np.stack(rows)


def calendars(p):
    """Draw all represented UTC years within each era, together across sites."""
    rng = np.random.default_rng(29183)
    count = np.zeros((op.DRAWS,len(p.ids)),int)
    for g in p.g:
        years,inv = np.unique(p.year[g],return_inverse=True)
        n = len(years)
        count[:,g] = rng.multinomial(n,np.full(n,1./n),op.DRAWS)[:,inv]
    return count


def resampled_weights(p,count):
    """Balance cells and eras in a whole-year draw, including empty cells."""
    w = np.zeros(count.shape,float)
    for g in p.g:
        cell = p.cell[g]
        n = count[:,g] @ (np.arange(op.N)==cell[:,None]).astype(float)
        v = count[:,g]*p.weight[cell]/np.maximum(n[:,cell],1.)
        w[:,g] = op.ratio(v,v.sum(axis=1,keepdims=True))/3.
    return w


def describe(p,d,count):
    y = outcomes(p,d.normal_m2)
    controls = np.column_stack([d.position,d.orientation,d.mag])
    cells,point = refit_mix(p,controls,y,np.ones(len(y)))
    draws = [v for q in count if (v:=refit_mix(p,controls,y,q)) is not None]
    values = np.stack([v[1] for v in draws])
    omitted = [refit_mix(p,controls,y,(p.region!=k).astype(float)) for k in np.unique(p.region)]
    out = {"pooled":terms(mean_contrast(p,y,p.w)), "cells":cells,
           "supported_cells_median":float(np.median([v[0] for v in draws])),
           "year_draws":len(draws)}
    for j,name in enumerate(("paired","geography","orientation","magnitude")):
        out[name] = dict(**terms(point[j]),
                         year_95={k:op.state.cycle.ranges(a) for k,a in terms(values[:,j].T).items()},
                         omit_region=[terms(v[1][j]) for v in omitted])
    out["magnitude_minus_orientation"] = dict(**terms(point[3]-point[2]),
        year_95={k:op.state.cycle.ranges(a) for k,a in terms((values[:,3]-values[:,2]).T).items()})
    return out


def magnitude_gap(p,d,count):
    """Resample both groups together. Retain their separate cell weights."""
    y = outcomes(p,d.normal_m2)
    draws = []
    for use in (d.mag<0.,d.mag>=0.):
        w = resampled_weights(p,count*use)
        means = np.empty((len(count),2,2,y.shape[1]))
        for j,g in enumerate(p.g[[0,-1]]):
            for k,half in enumerate((p.hit[:,0],~p.hit[:,0])):
                wt = np.where(g&half,w,0.)
                means[:,j,k] = op.ratio(wt @ y,wt.sum(axis=1,keepdims=True))
        draws.append(op.contrast(means.transpose(0,3,1,2)))
    return {name:op.ranges(v) for name,v in terms((draws[0]-draws[1]).T).items()}


def screen_change(p,d,count,quiet5):
    """Compare exclusions on common cells, carrying the same years through both."""
    y = outcomes(p,d.normal_m2)
    controls = np.column_stack([d.position,d.orientation,d.mag])
    def both(weights):
        key = 4*p.cell + 2*(p.era==2) + (~p.hit[:,0])
        n = np.bincount(key,weights=weights*quiet5*(p.era!=1),minlength=op.N*4)
        supported = (n.reshape(op.N,4)>0.).all(axis=1)
        if not supported.any():
            return None
        # Choose the same endpoint cells and fit adjustment slopes on
        # these cells alone. Include their middle years when fitting.
        w = weights*supported[p.cell]
        return supported,np.stack([refit_mix(p,controls,y,t)[1][[0,-1]] for t in (w,w*quiet5)])
    sites,z = both(np.ones(len(p.ids)))
    draws = np.stack([v[1] for w in count if (v:=both(w)) is not None])
    result = {"common":np.flatnonzero(sites).tolist(),"year_draws":len(draws),
              "removed":op.split_weights(p.g*(~quiet5),p.hit[:,0]).sum(axis=2).tolist()}
    for j,k in enumerate(("paired","adjusted")):
        change = draws[:,1,j]-draws[:,0,j]
        result[k] = {"original":terms(z[0,j]),"strict":terms(z[1,j]),
                     "change_year_95":{name:op.state.cycle.ranges(v) for name,v in terms(change.T).items()}}
    return result
