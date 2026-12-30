"""Paired conditional timing fits for the spring–neap follow-up."""
import numpy as np

if __package__:
    from . import loading_m2_models as models, loading_state as state, loading_receivers as receivers
else:
    import loading_m2_models as models, loading_state as state, loading_receivers as receivers

# First four terms are the original constituents. Nested fits keep those
# coefficients fixed. The two clock quadratures allow either phase of each term.
COLUMNS = {"main":4, "beat":5, "quadratic":6, "interactions":8}
CONTRASTS = {"joint":("interactions","main"), "beat":("beat","main"),
             "quadratic":("quadratic","main"), "modulation":("interactions","quadratic")}


def basis(unit, modulation=None):
    m, s = unit[:,:,0], unit[:,:,1]
    b = s*m.conj()
    extra = np.stack((b, m*s, m*b.conj(), s*b), axis=2)
    if modulation is not None:
        extra *= modulation[:,:,None]
    return np.concatenate((unit,extra),axis=2)


def training(x, blocks, changing):
    """Map each test event to weighted training events, without its block."""
    train, inverse, _, _ = models.training(x.p,blocks)
    if changing:
        return train[inverse,x.p.group]
    stable = train.reshape(len(train),3,2,-1).mean(axis=1)
    return stable[inverse,x.p.group%2]


def historical(x):
    """Pool only the two earlier eras. Only the last is scored."""
    return x.w[:2].mean(axis=0)[x.p.group%2]


def logp(b, train, selected, names, scale=1.):
    """Conditional log probabilities for one or more refitted calendars.

    For weak harmonics use b_fit = 2 × mean(centered unit phasor).
    Subtract the sampled grid mean before fitting each term. Enumerate
    all 127 candidates to normalize joint rates, even for the shifted fits.
    """
    n, t, k = b.shape
    obs = b[np.arange(n)[:,None],selected]-b.mean(axis=1,keepdims=True)
    coef = 2.*(train @ obs.reshape(n,-1)).reshape(n,-1,k)
    coef[:,:,4:] *= scale
    # Evaluate nested sums without recomputing the lower-order terms.
    terms = np.zeros((n,t,selected.shape[1]))
    start = 0
    for name in sorted(names, key=COLUMNS.get):
        stop = COLUMNS[name]
        a = b[:,:,start:stop]
        c = coef[:,:,start:stop].transpose(0,2,1)
        terms += a.real @ c.real + a.imag @ c.imag
        yield name, state.log_weights(terms)
        start = stop


def fit(b, train, names=COLUMNS, scale=1.):
    zero = np.zeros((len(b),1),dtype=int)
    return {k:lp[:,:,0] for k,lp in logp(b,train,zero,names,scale)}


def compare(x, a, b):
    diff = a[:,0]-b[:,0]
    report = state.timing_log(x.p,diff)
    grouped = state.group_means(x.p,diff)
    region = []
    for label in np.unique(x.p.clusters):
        ok = x.p.clusters == label
        region.append(np.average(grouped[ok].mean(axis=1), weights=x.p.weight[ok]))
    return {**report, "region_nats":region,"regions_improved":int((np.array(region)>0.).sum()),
            "by_era_depth_nats":(x.p.weight @ grouped).reshape(3,2).tolist()}


def comparisons(x, fitted):
    return {k:compare(x,fitted[a],fitted[b]) for k,(a,b) in CONTRASTS.items()}


def holdout(x,b):
    first = historical(x)
    last = x.w[-1].mean(axis=0)
    if np.any(first[:,last>0.]):
        raise ValueError("late response used for fitting")
    logs = fit(b,first)
    out = {}
    for label,v in logs.items():
        stress = np.einsum("nt,nt->n",np.exp(v),x.z[:,:,0].real)
        shallow,deep = x.w[-1] @ stress
        out[label] = {"log_vs_uniform":last @ (v[:,0]+np.log(v.shape[1])),
                      "log_vs_main":last @ (v[:,0]-logs["main"][:,0]),
                      "deep_m2_pa":deep,"gap_pa":deep-shallow}
    return out


def refit(x, b, train, report, shifts):
    """Shift each year jointly and refit all training and omitted clocks."""
    values = {key:[] for key in COLUMNS}
    weights = x.w.mean(axis=(0,1))
    for first in range(0,shifts.shape[1],64):
        indices = shifts[:,first:first+64]
        for key,lp in logp(b,train,indices,COLUMNS):
            chosen = np.take_along_axis(lp,indices[:,None,:],axis=1)[:,0]
            values[key].append(weights @ chosen)
    for k,(a,base) in CONTRASTS.items():
        null = np.concatenate(values[a])-np.concatenate(values[base])
        score = report[k]["balanced_nats"]
        report[k]["refit"] = {"draws":len(null),"central_95":state.cycle.ranges(null),
                              "upper_tail":(1+int((null>=score).sum()))/(len(null)+1)}


def evaluate(x, modulation, summarize):
    b = basis(x.unit)
    weighted = basis(x.unit,modulation)
    shifts = receivers.rotations(x.years)[:,:state.cycle.DRAWS]
    out = {"train_early_score_late":holdout(x,b)}
    actual = state.change(state.gap_by_cell(x.p,x.z[:,0,0].real))
    for name,changing in (("steady",False),("by_era",True)):
        train = training(x,x.p.clusters[x.p.cell_index],changing)
        fitted = fit(b,train)
        fits = {key:summarize(x,log) for key,log in fitted.items()}
        changes = {key:state.change(np.array(v["cell_gaps_pa"])) for key,v in fits.items()}
        for key,summary in fits.items():
            summary["m2_error_vs_main"] = state.error(x.p,actual,changes[key],changes["main"])
            summary["vs_uniform"] = state.timing_log(x.p,fitted[key][:,0]+np.log(b.shape[1]))
        scores = comparisons(x,fitted)
        refit(x,b,train,scores,shifts)
        years = fit(b,training(x,x.years,changing))
        sensitivity = {}
        for variant,terms,scale in (("amplitude",weighted,1.),("quarter_strength",b,.25)):
            alt = fit(terms,train,["interactions"],scale)["interactions"]
            sensitivity[variant] = {"score_vs_main":compare(x,alt,fitted["main"]),
                                    "model":summarize(x,alt)}
        out[name] = {"models":fits, "region":scores, "year":comparisons(x,years),
                     "sensitivity":sensitivity}
    return out
