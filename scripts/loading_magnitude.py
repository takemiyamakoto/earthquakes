"""Magnitude dependence of ocean loading on the fixed eleven-cell panel."""
import json
from types import SimpleNamespace

import numpy as np

if __package__:
    from . import loading_stress_rate as sr, loading_opposition as op, loading_state as state
    from . import loading_magnitude_mix as mix, loading_magnitude_pairs as pairs, loading_magnitude_fit as fit
else:
    import loading_stress_rate as sr, loading_opposition as op, loading_state as state
    import loading_magnitude_mix as mix, loading_magnitude_pairs as pairs, loading_magnitude_fit as fit

SOURCE = state.CACHE/"magnitude.json"
PREVIOUS = state.STUDY/"stress-rate-results.json"
PLAN = state.STUDY/"magnitude-plan.md"


def read():
    x = sr.read()
    src = json.loads(SOURCE.read_text())
    rows = src["targets"]
    expected = json.loads(sr.SOURCE.read_text())["targets"]
    if (src["panel_sha256"]!=state.sha(op.SOURCE) or
        [v["index"] for v in rows]!=[v["index"] for v in expected] or
        not np.allclose([v["time"] for v in rows],x.time,atol=1.e-8,rtol=0.)):
        raise ValueError("orientation panel changed")
    x.dc,x.span = mix.orientation(np.array([v["planes"] for v in rows]))
    ref = np.array([v["mechanism"] for v in rows])*np.sqrt([1,1,1,2,2,2])
    if not np.allclose(x.dc,ref,atol=1.e-8,rtol=0.):
        raise ValueError("inconsistent mechanisms")
    return x


def data(x,p):
    i = p.ids
    position = mix.position(x.lat[i],x.lon[i],x.depth[i],x.center[p.cell])
    orientation = np.column_stack([x.dc[i],x.span[i]])
    # Keep all eleven cell terms. Ridge gives a unique fit even though
    # their sum is the intercept and both tensors have zero trace.
    geography = np.column_stack([np.eye(op.N)[p.cell],position])
    mag = (x.mw[i]-5.5)/.5
    def series(coef):
        return (x.phase[i]*coef[i,None,:]).real
    normal,shear,dry = map(series,(x.unclamp,x.shear,x.solid_normal))
    def centered(v):
        return v-v.mean(axis=1,keepdims=True)
    normal_m2 = .6*centered(normal[:,:,0])
    if not np.allclose(normal_m2+centered(shear[:,:,0]),p.y,rtol=0.,atol=1.e-7):
        raise ValueError("M2 stress split changed")
    return SimpleNamespace(position=position,orientation=orientation,geography=geography,
                           mag=mag,normal_m2=normal_m2,normal=normal/1000.,shear=shear/1000.,
                           dry=dry/1000.,rate=sr.forcing(x,p).design[:,:,1:])


def drivers(p,d,case="adjusted"):
    """Both models share all terms except the magnitude response to unclamping."""
    m = d.mag
    if case=="binary":
        m = np.where(m<0.,-.5,.5)
    if case=="capped":
        m = np.minimum(m,1.)
    waves = slice(1,None) if case=="no_m2" else slice(None)
    t = d.shear[:,:,waves].sum(axis=2)
    u = d.normal[:,:,waves].sum(axis=2)
    z = np.ones((len(m),1))
    if case!="simple":
        z = np.column_stack([z,d.geography])
    if case not in ("simple","geography"):
        z = np.column_stack([z,d.orientation])
    # These event constants modify the tidal slopes. An additive constant
    # alone would disappear on normalization over the candidate times.
    a = np.concatenate([t[:,:,None]*z[:,None],u[:,:,None]*z[:,None],(t*m[:,None])[:,:,None]],axis=2)
    extra = (u*m[:,None])[:,:,None]
    if case=="rate":
        a = np.concatenate([a,d.rate],axis=2)
    elif case=="split":
        # Distinct slopes in the two halves, assigned at every candidate.
        def split(v):
            return np.concatenate([v*p.hit[:,:,None],v*~p.hit[:,:,None]],axis=2)
        a,extra = split(a),split(extra)
    elif case=="components":
        # U = dry tension + pore perturbation. Let the two magnitude
        # slopes differ, with their individual main effects in both fits.
        dry = d.dry.sum(axis=2)
        a = np.concatenate([a,dry[:,:,None]],axis=2)
        extra = np.stack([dry,u-dry],axis=2)*m[:,None,None]
    return a,np.concatenate([a,extra],axis=2)


def replay(p,d,prior):
    out = {}
    for name,keep in (("expanded",np.ones(len(p.ids),bool)),("original",d.mag>=0),("added",d.mag<0)):
        w = np.stack([op.weights(p.cell,g&keep,p.weight) for g in p.g])
        y = mix.outcomes(p,d.normal_m2)
        v = mix.terms(mix.mean_contrast(p,y,w))
        v["n"] = int(keep.sum())
        ob = (prior if name=="expanded" else prior["samples"][name])["observed"]
        parts = ob["parts"]
        if not np.allclose([v["pa"],v["projection"],v["normal_pa"],v["shear_pa"]],
                           [ob["contrast_pa"],ob["projection_contrast"],
                            parts["solid_normal"]["contrast_pa"]+parts["pore"]["contrast_pa"],
                            parts["shear"]["contrast_pa"]],atol=1.e-7,rtol=0.):
            raise ValueError("prior subset changed")
        out[name] = v
    return out


def main_fit(x,p,d,prior,count):
    ab = drivers(p,d)
    result = {"samples":replay(p,d,prior),"mix":mix.describe(p,d,count),
              "pairs":pairs.compare(x,p,x.dc[p.ids]),
              "slope":fit.sensitivity(p,ab[1],count),
              "regional":fit.evaluate(p,d,ab),"era":fit.evaluate(p,d,ab,changing=True),
              "years":fit.evaluate(p,d,ab,calendar=True)}
    return result


def checks(x,p,d):
    out = {}
    for k in ("simple","geography","binary","capped","split","rate","components","no_m2"):
        ab = drivers(p,d,k)
        out[k] = fit.evaluate(p,d,ab)
        if k=="split":
            out["split_by_era"] = fit.evaluate(p,d,ab,changing=True)
    for k,penalty in (("weak",.05),("strong",1.)):
        out[k] = fit.evaluate(p,d,drivers(p,d),penalty=penalty)
    for k,screen,deep in (("quiet5",x.quiet5,True),("all",np.ones(len(x.mw),bool),True),
                          ("shallow",x.quiet,False)):
        q = sr.panel(x,(x.mw>=5.)&screen,deep)
        v = data(x,q)
        out[k] = fit.evaluate(q,v,drivers(q,v))
        out[k]["events"] = len(q.ids)
        out[k]["observed"] = mix.terms(mix.mean_contrast(q,mix.outcomes(q,v.normal_m2),q.w))
    return out


def chart(result):
    rows = []
    for k,label in (("pooled","All 11 locations"),("paired","Same 7 locations"),
                    ("geography","+ Position and depth"),("orientation","+ Fault orientation"),
                    ("magnitude","+ Magnitude")):
        v = result["mix"][k]
        rows.append({"label":label,"pa":v["pa"],"projection":v["projection"]})
    models = []
    for v,label in ((result["regional"],"Steady response"),(result["era"],"Response by era"),
                    (result["checks"]["split"],"By tidal half"),
                    (result["checks"]["split_by_era"],"By tidal half and era")):
        models.append({"label":label,"base_pa":v["base"]["contrast_pa"],
                       "added_pa":v["added"]["contrast_pa"],"gain":v["added"]["gain_nats"]})
    return {"rows":rows,"models":models}


def run():
    prior = json.loads(PREVIOUS.read_text())
    x = read()
    p = sr.panel(x,(x.mw>=5.)&x.quiet)
    d = data(x,p)
    count = mix.calendars(p)
    result = main_fit(x,p,d,prior,count)
    result["gap_years"] = mix.magnitude_gap(p,d,count)
    result["screen"] = mix.screen_change(p,d,count,x.quiet5[p.ids])
    result["checks"] = checks(x,p,d)
    result["validation"] = fit.validation(p,drivers(p,d))
    added = result["regional"]["added"]
    if abs(result["validation"]["shift"]["gain_nats"]-added["gain_nats"])>1.e-9:
        raise ValueError("zero calendar changed")
    result["equal_region_gain_nats"] = np.mean(added["by_region_nats"])
    result["regions"] = [{"cells":x.center[x.region==k].tolist(),"events":int((p.region==k).sum()),
                          "weight":float(p.w.mean(axis=0)[p.region==k].sum()),
                          "gain_nats":added["by_region_nats"][int(k)]} for k in np.unique(p.region)]
    result.update({"plan_sha256":state.sha(PLAN),"previous_sha256":state.sha(PREVIOUS),
                   "checks_sha256":state.sha(state.STUDY/"magnitude-checks.md"),
                   "eras":op.ERAS,"chart":chart(result)})
    return result


if __name__=="__main__":
    print(json.dumps(run(),indent=2,sort_keys=True,allow_nan=False))
