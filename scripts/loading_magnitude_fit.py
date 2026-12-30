"""Paired comparisons within the same event-specific timing grids."""
import numpy as np

if __package__:
    from . import loading_stress_rate_models as models, loading_opposition as op
    from . import loading_magnitude_mix as mix
else:
    import loading_stress_rate_models as models, loading_opposition as op
    import loading_magnitude_mix as mix


def prediction(p,normal,log):
    prob = np.exp(log)
    phase = models.phase_by_half(p,prob)
    projection = np.array([phase[k]["projection"] for k in op.HALVES]).T
    values = []
    for half in (p.hit,~p.hit):
        v = prob*half
        values.append((p.w @ (v*normal).sum(axis=1))/(p.w @ v.sum(axis=1)))
    return {"projection":op.contrast(projection),"phase":phase,
            "normal_pa":op.contrast(np.stack(values,axis=1))}


def evaluate(p,d,ab,changing=False,calendar=False,penalty=.25):
    features = dict(zip(("level","added"),ab,strict=True))
    blocks = p.year if calendar else p.region
    fits,logs = models.evaluate(p,features,blocks,changing,penalty)
    for k,v in fits.items():
        v.update(prediction(p,d.normal_m2,logs[k]))
    delta = logs["added"][:,0]-logs["level"][:,0]
    gain = {}
    for key,ids in (("smaller",d.mag<0.),("larger",d.mag>=0.)):
        wt = p.w.mean(axis=0)[ids]
        gain[key] = np.average(delta[ids],weights=wt)
    return {"base":fits["level"],"added":fits["added"],"subset_gain_nats":gain}


def sensitivity(p,features,count):
    """Last coefficient per kPa per 0.5 Mw. Refit the one-step estimator."""
    a = features-features.mean(axis=1,keepdims=True)
    n,t,k = a.shape
    outer = (a.transpose(0,2,1) @ a/t).reshape(n,-1)
    def estimate(w):
        info = (w @ outer).reshape(-1,k,k)+.25*np.eye(k)
        score = w @ a[:,0]
        return np.linalg.solve(info,score[:,:,None])[:,-1,0]
    w = mix.resampled_weights(p,count)
    draws = np.concatenate([estimate(w[j:j+64]) for j in range(0,len(w),64)])
    endpoint = []
    for g in p.g[[0,-1]]:
        sub = w[:,g]*3.
        def era_estimate(v):
            info = (v @ outer[g]).reshape(-1,k,k)+.25*np.eye(k)
            return np.linalg.solve(info,(v @ a[g,0])[:,:,None])[:,-1,0]
        endpoint.append(np.concatenate([era_estimate(sub[j:j+64]) for j in range(0,len(sub),64)]))
    train,_ = models.training(p,p.region)
    return {"coefficient":estimate(p.w.mean(axis=0,keepdims=True))[0],
            "year_95":op.state.cycle.ranges(draws),"draws":len(draws),
            "omit_region":estimate(train).tolist(),"by_era":estimate(p.w).tolist(),
            "change_year_95":op.state.cycle.ranges(endpoint[1]-endpoint[0])}


def validation(p,ab):
    features = dict(zip(("level","added"),ab,strict=True))
    return {"shift":models.refit(p,features,False)["added"],
            "late":models.late(p,features)}
