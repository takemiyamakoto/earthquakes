"""Conditional timing and regional transfer at fixed mechanisms and years."""
import numpy as np

if __package__:
    from . import loading_opposition as op, loading_state as state, loading_m2 as m2
else:
    import loading_opposition as op, loading_state as state, loading_m2 as m2


def training(p, blocks, changing=False):
    """One row per omitted block and response group, sharing no test times."""
    _, inv = np.unique(blocks,return_inverse=True)
    train = []
    for j in range(inv.max()+1):
        # If a calendar year is held out, redistribute only among remaining
        # events of that same cell and era. Drop empty cells for that era.
        w = np.stack([op.weights(p.cell,g & (inv!=j),p.weight) for g in p.g])
        train.extend(w if changing else [w.mean(axis=0)])
    return np.stack(train), 3*inv+p.era if changing else inv


def transfer(p):
    return p.w[:2].mean(axis=0,keepdims=True), np.zeros(len(p.ids),int)


def moments(features, design, penalty=.25):
    """Take one ridge-regularized Newton step at uniform timing."""
    train, inv = design
    a = features-features.mean(axis=1,keepdims=True)
    n,t,k = a.shape
    info = (a.transpose(0,2,1) @ a)/t
    matrix = (train @ info.reshape(n,-1)).reshape(len(train),k,k)
    return a,train,inv,matrix+penalty*np.eye(k)


def fit(prepared, slots):
    """Fit each calendar on other blocks. Last dimension indexes refits."""
    a,train,inv,matrix = prepared
    n,t,k = a.shape
    selected = a[np.arange(n)[:,None],slots]
    score = (train @ selected.reshape(n,-1)).reshape(len(train),-1,k)
    coef = np.linalg.solve(matrix,score.transpose(0,2,1))
    return state.log_weights(a @ coef[inv])


def estimated(p, prob):
    """Average numerators and denominators over all possible alignment labels."""
    return np.stack([op.ratio(p.w @ (prob*half*p.y).sum(axis=1),
                              p.w @ (prob*half).sum(axis=1)) for half in (p.hit,~p.hit)],axis=1)


def phase_by_half(p, prob):
    """Keep unit phase separate from the magnitude of the M2 response."""
    out = {}
    for name,half in zip(op.HALVES,(p.hit,~p.hit),strict=True):
        mass = prob*half
        z = (p.w @ (mass*p.u).sum(axis=1))/(p.w @ mass.sum(axis=1))
        out[name] = {"r":abs(z).tolist(), "phase_h":[m2.hours(a) for a in z],
                     "projection":z.real.tolist(), "rotation_h":m2.hours(z[-1]*z[0].conj())}
    return out


def cell_values(p, prob):
    weight = (np.arange(op.N)[:,None,None]==p.cell)*p.g[None,[0,-1],:]
    # One pair of within-cell means in each half, with each time contributing
    # in proportion to the conditional probability assigned to that time.
    means = np.stack([op.ratio(weight @ (prob*half*p.y).sum(axis=1),
                               weight @ (prob*half).sum(axis=1)) for half in (p.hit,~p.hit)],axis=2)
    return op.contrast(means)


def score(p, logp, baseline, observed):
    weight = p.w.mean(axis=0)
    prob = np.exp(logp)
    means = estimated(p,prob)
    change = op.contrast(means)
    model = cell_values(p,prob)
    good = np.isfinite(observed)
    residual = model[good]-observed[good]
    gain = logp[:,0]-baseline[:,0]
    region = [np.average(gain[p.region==i],weights=weight[p.region==i]) for i in np.unique(p.region)]
    inner = {}
    for name,half in zip(op.HALVES,(p.hit,~p.hit),strict=True):
        delta = gain-np.log((prob*half).sum(axis=1))+np.log((np.exp(baseline)*half).sum(axis=1))
        w = p.w*half[:,0]
        inner[name] = (w @ delta/w.sum(axis=1)).mean()
    z = p.w @ (prob*p.u).sum(axis=1)
    return {"means_pa":means.tolist(), "contrast_pa":change,
            "by_cell_pa":[float(a) if np.isfinite(a) else None for a in model],
            "cells":int(good.sum()),
            "cell_rmse_pa":np.sqrt(np.average(residual**2,weights=p.weight[good])) if good.any() else None,
            "cell_directions_correct":int((model[good]*observed[good]>0.).sum()),
            "unit_r":abs(z).tolist(), "phase_h":[m2.hours(a) for a in z],
            "rotation_h":m2.hours(z[2]*z[0].conj()),
            "uniform_nats":weight @ (logp[:,0]+np.log(prob.shape[1])),
            "gain_nats":weight @ gain,"by_region_nats":region,
            "regions_improved":int((np.array(region)>0.).sum()),"within_half_nats":inner}


def evaluate(p, features, blocks, changing=False, penalty=.25):
    design = training(p,blocks,changing)
    index = np.zeros((len(p.ids),1),int)
    logs = {k:fit(moments(a,design,penalty),index)[:,:,0] for k,a in features.items()}
    actual = np.zeros_like(p.y)
    actual[:,0] = 1.
    observed = cell_values(p,actual)
    result = {k:score(p,v,logs["level"],observed) for k,v in logs.items()}
    return result,logs


def late(p, features):
    design = transfer(p)
    if design[0][0,p.g[-1]].any():
        raise ValueError("training includes last era")
    out = {}
    for key,a in features.items():
        log = fit(moments(a,design),np.zeros((len(p.ids),1),int))[:,:,0]
        out[key] = {"uniform_nats":p.w[-1] @ (log[:,0]+np.log(log.shape[1])),
                    "means_pa":estimated(p,np.exp(log))[-1].tolist()}
    for v in out.values():
        v["gain_nats"] = v["uniform_nats"]-out["level"]["uniform_nats"]
    return out


def refit(p, family, changing):
    """Same shift for all receivers in a calendar year, refit every fold."""
    shifts = op.beats.hydro.receivers.rotations(p.year)[:,:op.DRAWS]
    slots = np.column_stack((np.zeros(len(p.ids),int),shifts))
    design = training(p,p.region,changing)
    weight = p.w.mean(axis=0)
    out = {}
    for name,a in family.items():
        prepared = moments(a,design)
        scores = []
        for start in range(0,slots.shape[1],48):
            j = slots[:,start:start+48]
            logs = fit(prepared,j)
            scores.append(weight @ np.take_along_axis(logs,j[:,None,:],axis=1)[:,0])
        out[name] = np.concatenate(scores)
    result = {}
    for key in family:
        if key=="level":
            continue
        obs,*draws = out[key]-out["level"]
        result[key] = {"gain_nats":obs,"shift_95":state.cycle.ranges(draws),
                       "upper_tail":m2.tail(obs,np.array(draws)),"draws":len(draws)}
    return result
