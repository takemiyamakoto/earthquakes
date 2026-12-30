"""Earthquake sequences and the M2 opposition comparison, 1986–2025."""
import json

import numpy as np

if __package__:
    from . import loading_magnitude as mag, loading_magnitude_mix as mix
    from . import loading_cluster_rate as rate, loading_cluster_links as links
    from . import loading_cluster_comcat as comcat
else:
    import loading_magnitude as mag, loading_magnitude_mix as mix
    import loading_cluster_rate as rate, loading_cluster_links as links
    import loading_cluster_comcat as comcat

op,state = mag.op,mag.state
SOURCE = state.CACHE/"clusters.json"
PREVIOUS = state.STUDY/"magnitude-results.json"
PLAN = state.STUDY/"clusters-plan.md"


def read():
    x = mag.read()
    src = json.loads(SOURCE.read_text())
    rows = src["targets"]
    expected = json.loads(mag.SOURCE.read_text())["targets"]
    events = np.array(src["events"])
    x.event = np.array([r["event"] for r in rows])
    if (src["panel_sha256"]!=state.sha(op.SOURCE) or
            [r["index"] for r in rows]!=[r["index"] for r in expected] or
            np.any(np.diff(events[:,0])<=0.) or events[0,0]<rate.BOUND[0]-366 or
            events[-1,0]>=rate.BOUND[-1] or
            not np.allclose(events[x.event],np.column_stack([x.time,x.lat,x.lon,x.depth,x.mw]),
                            rtol=0.,atol=1.e-8)):
        raise ValueError("unexpected catalog, order or targets")
    x.shifted = mag.sr.m2.complex_pair(np.array([v["clock"] for v in rows]).reshape(-1,127,2,2))
    if not np.allclose(x.shifted[:,0],x.phase[:,0,:2],atol=1.e-9,rtol=0.):
        raise ValueError("shifted clock changed original phases")
    return x,events


def balance(p,mult):
    """Split each cell's original weight proportionally, including fractional votes."""
    mult = np.atleast_2d(mult).astype(float)
    if not np.isfinite(mult).all() or (mult<0.).any():
        raise ValueError("invalid event weights")
    w = np.zeros_like(mult)
    for g in p.g:
        cell = p.cell[g]
        mass = mult[:,g] @ (np.arange(len(p.weight))==cell[:,None]).astype(float)
        w[:,g] = mult[:,g]*p.weight[cell]/np.where(mass[:,cell]>0,mass[:,cell],1.)
    return w


def means(p,mult):
    w = balance(p,mult)
    y = np.column_stack([p.y[:,0],p.u[:,0].real,p.u[:,0].imag])
    out = np.empty((len(w),3,2,3))
    for j,g in enumerate(p.g):
        for k,h in enumerate((p.hit[:,0],~p.hit[:,0])):
            z = w*(g&h)
            out[:,j,k] = op.ratio(z @ y,z.sum(axis=1,keepdims=True))
    return out


def contrasts(table):
    return op.contrast(table[:,:,:,:2].transpose(0,3,1,2))


def sample(p,mult,draws,base=None):
    table = means(p,mult)
    n = (p.g & (mult>0))
    v = {"n":int(n.sum()),"counts":op.split_weights(n,p.hit[:,0]).sum(axis=2).tolist(),
         "cells":[len(np.unique(p.cell[g])) for g in n],"halves":{}}
    for j,name in enumerate(op.HALVES):
        y = table[0,:,j]
        phase = y[:,1]+1j*y[:,2]
        v["halves"][name] = {"pa":y[:,0].tolist(),"projection":y[:,1].tolist(),
                            "r":abs(phase).tolist(),"phase_h":[op.m2.hours(z) for z in phase],
                            "rotation_h":op.m2.hours(phase[-1]*phase[0].conj())}
    sims = contrasts(means(p,draws*mult))
    for j,key in enumerate(("pa","projection")):
        v[key] = contrasts(table)[0,j]
        v[key+"_years"] = op.ranges(sims[:,j])
        if base is not None:
            v[key+"_change_years"] = op.ranges(sims[:,j]-base[:,j])
    return v,sims


def aftershocks(x,events,panel,**kwargs):
    fields = rate.fields(events,x.center,**kwargs)
    current = fields.year>=1986
    if not (np.array_equal(fields.ids[current],x.event[panel.ids]) and
            np.array_equal(fields.cell[current],panel.cell) and np.array_equal(fields.year[current],panel.year)):
        raise ValueError("different deep target sample")
    trigger,week,stats = rate.rolling(fields)
    return trigger[current],week[current],stats


def groups(q,trigger,week):
    extra = q.quiet&~q.quiet5
    masks = {"kept":q.quiet5,"close":extra&q.compact,"other":extra&~q.compact,"prior_large":~q.quiet}
    out = {}
    for k,g in masks.items():
        out[k] = {"n":int(g.sum()),"prob":trigger[g].mean(),"week":week[g].mean(),
                  "expected":trigger[g].sum(),"over_half":int((trigger[g]>.5).sum())}
    return out


def compare(p,q,trigger,draws):
    all_events = np.ones(len(p.ids))
    samples = {"original":q.quiet,"all":all_events,"strict":q.quiet5,
               "background":q.quiet*(1.-trigger),"all_background":1.-trigger,
               "near_excluded":q.quiet&~q.compact,"other_excluded":q.quiet5|(q.quiet&q.compact),
               "month_excluded":q.quiet&~q.month}
    stats = {}
    for label,root in q.families.items():
        w,first,stats[label] = links.family_weights(root,q.quiet)
        samples[label+"_weight"] = w
        samples[label+"_first"] = first
    out,sim = {},{}
    for k,v in samples.items():
        out[k],sim[k] = sample(p,v,draws,sim.get("original"))
    for j,key in enumerate(("pa","projection")):
        out["all_background"][key+"_change_all_years"] = op.ranges(sim["all_background"][:,j]-sim["all"][:,j])
    # The change when dropping a group depends on the weights left.
    # Average its contribution over both possible orders.
    split = {}
    for a,b in (("near_excluded","other_excluded"),("other_excluded","near_excluded")):
        entry = {}
        for j,key in enumerate(("pa","projection")):
            entry[key] = .5*(out[a][key]-out["original"][key]+out["strict"][key]-out[b][key])
            entry[key+"_years"] = op.ranges(.5*(sim[a][:,j]-sim["original"][:,j]+sim["strict"][:,j]-sim[b][:,j]))
        split[a] = entry
    return out,stats,split


def robustness(x,p,q,events):
    out = {}
    for k,pars in (("narrow",dict(scale=.5)),("wide",dict(scale=2.)),
                   ("monthly",dict(days=30.)),("slow",dict(c=.1,p=1.)),
                   ("cell_average",dict(average=True)),("parents55",dict(threshold=5.5))):
        trigger,week,s = aftershocks(x,events,p,**pars)
        s.pop("by_year")
        z = contrasts(means(p,q.quiet*(1.-trigger)))[0]
        out[k] = {"pa":z[0],"projection":z[1],"groups":groups(q,trigger,week),"score":s}
    return out


def influence(p,q,trigger):
    out = {}
    for name,key in (("cell",p.cell),("region",p.region),("family",q.families["wide"]),
                     ("monthly_family",q.families["month"])):
        mask = key[None,:]!=np.unique(key[q.quiet])[:,None]
        unweighted = contrasts(means(p,mask*q.quiet))
        weighted = contrasts(means(p,mask*q.quiet*(1.-trigger)))
        delta = weighted-unweighted
        out[name] = {k:{"min":v.min(axis=0).tolist(),"max":v.max(axis=0).tolist()}
                     for k,v in (("original",unweighted),("background",weighted),("change",delta))}
    return out


def adjusted(p,d,q,trigger):
    # refit_mix accepts multiplicities of one or greater. Scaling all
    # positive votes equally leaves its within-stratum estimates unchanged.
    v = mix.outcomes(p,d.normal_m2)
    controls = np.column_stack([d.position,d.orientation,d.mag])
    out = {}
    for name,a in (("original",q.quiet),("background",q.quiet*(1.-trigger))):
        n,values = mix.refit_mix(p,controls,v,a/a[a>0].min())
        out[name] = {"cells":n,"paired":mix.terms(values[0]),"adjusted":mix.terms(values[-1])}
    return out


def shifted(x,p,q,trigger):
    weights = balance(p,np.stack([q.quiet,q.quiet*(1.-trigger),q.quiet5]))
    out = {}
    for key,root in (("wide",q.families["wide"]),("month",q.families["month"]),
                     ("individual",np.arange(len(p.ids)))):
        out[key] = {}
        for name,v in zip(("original","background","strict"),weights,strict=True):
            out[key][name] = links.rotations(x,p,root,p.g*v)
    return out


def shuffle(p,q,trigger):
    """Reassign weights within the same location, era and observed alignment."""
    key = (6*p.cell + 2*p.era + (~p.hit[:,0]))
    rng = np.random.default_rng(70451)
    idx = np.tile(np.arange(len(key)),(op.DRAWS,1))
    for k in np.unique(key[q.quiet]):
        candidates = np.flatnonzero((key==k)&q.quiet)
        idx[:,candidates] = rng.permuted(idx[:,candidates],axis=1)
    baseline = contrasts(means(p,q.quiet))[0]
    out = {}
    for name,w in (("strict",q.quiet5),("background",q.quiet*(1.-trigger))):
        actual = contrasts(means(p,w))[0]-baseline
        delta = contrasts(means(p,w[idx]))-baseline
        out[name] = {}
        for j,k in enumerate(("pa","projection")):
            out[name][k] = {"change":actual[j],"mean":delta[:,j].mean(),
                            "lower_tail":op.m2.tail(-actual[j],-delta[:,j]),**op.ranges(delta[:,j])}
    return out


def breakdown(p,score):
    gain = np.array(score["gain_by_cell"])
    n = np.bincount(p.cell,minlength=len(gain))
    score["omit_cell_gain_nats"] = ((gain.sum()-gain)/(len(p.ids)-n)).tolist()
    rows = []
    for area in np.unique(p.region):
        cells = np.unique(p.cell[p.region==area])
        rows.append({"cells":cells.tolist(),"n":int(n[cells].sum()),
                     "gain_nats":gain[cells].sum()/n[cells].sum()})
    score["regions"] = rows


def chart(out):
    rows = []
    for k,label in (("all","All deep events"),("original","Original screen"),
                    ("background","Aftershock weighting"),("wide_weight","One vote per sequence"),
                    ("near_excluded","Exclude close neighbors"),("strict","Stricter screen")):
        v = out["samples"][k]
        rows.append({"label":label,"n":v["n"],"pa":v["pa"],"projection":v["projection"],
                     "pa_range":v["pa_years"]["central_95"],
                     "projection_range":v["projection_years"]["central_95"]})
    labels = (("kept","Kept by both screens"),("close","Extra exclusions, close"),
              ("other","Extra exclusions, farther"),("prior_large","Excluded by both"))
    return {"rows":rows,"groups":[{"label":label,"n":out["groups"][k]["n"],
                                    "prob":out["groups"][k]["prob"]} for k,label in labels]}


def run():
    x,events = read()
    p = mag.sr.panel(x,x.mw>=5.)
    q = links.links(events,x.event[p.ids])
    if not (np.array_equal(x.quiet[p.ids],q.quiet) and np.array_equal(x.quiet5[p.ids],q.quiet5)):
        raise ValueError("earlier screens do not match")
    trigger,week,score = aftershocks(x,events,p)
    breakdown(p,score)
    samples,families,split = compare(p,q,trigger,mix.calendars(p))
    prior = json.loads(PREVIOUS.read_text())
    for name,old in (("original",prior["samples"]["expanded"]),
                     ("all",prior["checks"]["all"]["observed"]),
                     ("strict",prior["checks"]["quiet5"]["observed"])):
        if any(abs(samples[name][k]-old[k])>1.e-7 for k in ("pa","projection")):
            raise ValueError("previous M2 comparison changed")
    out = {"samples":samples,"score":score,"families":families,"split":split,"groups":groups(q,trigger,week),
           "plan_sha256":state.sha(PLAN),"previous_sha256":state.sha(PREVIOUS),
           "checks_sha256":state.sha(state.STUDY/"clusters-checks.md"),
           "history_count":len(events),"parent_count":int((events[:,4]>=5.).sum()),
           "centers":x.center.tolist(),"eras":op.ERAS,
           "influence":influence(p,q,trigger),"sensitivity":robustness(x,p,q,events),
           "controlled":adjusted(p,mag.data(x,p),q,trigger),
           "shifts":shifted(x,p,q,trigger),"shuffle":shuffle(p,q,trigger),
           "comcat":comcat.compare(x,mag.sr.panel(x,(x.mw>=5.)&x.quiet))}
    out["chart"] = chart(out)
    return out


if __name__=="__main__":
    print(json.dumps(run(),indent=2,sort_keys=True,allow_nan=False))
