"""Ocean stress rate and shear direction on the fixed opposition panel."""
import json
from types import SimpleNamespace

import numpy as np

if __package__:
    from . import loading_opposition as op, loading_state as state, loading_m2 as m2
else:
    import loading_opposition as op, loading_state as state, loading_m2 as m2

PLAN = state.STUDY/"stress-rate-plan.md"
PREVIOUS = state.STUDY/"opposition-results.json"
SOURCE = state.CACHE/"stress-rate.json"


def read():
    x = op.load()
    src = json.loads(SOURCE.read_text())
    rows = src["targets"]
    if (src["panel_sha256"]!=state.sha(op.SOURCE) or src["friction"]!=.6 or src["minutes"]!=1 or
            [r["index"] for r in rows]!=np.flatnonzero(x.year>=1986).tolist()):
        raise ValueError("unexpected time panel")
    keep = x.year>=1986
    for name, value in vars(x).items():
        if isinstance(value,np.ndarray) and value.shape[:1]==keep.shape:
            setattr(x,name,value[keep])
    if not np.allclose([q["time"] for q in rows],x.time,rtol=0.,atol=1.e-8):
        raise ValueError("wrong order")
    phase = json.loads(op.SOURCE.read_text())["targets"]
    x.phase = m2.complex_pair(np.array([phase[r["index"]]["times"] for r in rows]).reshape(-1,127,4,2))
    for field in ("shear","unclamp","solid_normal","transverse","per_hour"):
        setattr(x,field,m2.complex_pair([r[field] for r in rows]))
    x.cfs = x.shear+.6*x.unclamp
    x.error = abs(x.phase*x.cfs[:,None,:]-x.raw).max()
    if x.error>1.e-6:
        raise ValueError("Coulomb response changed")
    x.step = np.array([r["max_step_difference_pa_h"] for r in rows])
    return x


def vectors(u,v,du,dv,floor=.1):
    """Regularized cosines and absolute in-plane rotation in radians per hour."""
    radius2 = u*u+v*v
    speed2 = du*du+dv*dv
    def stable(square):
        return square+floor**2*square.mean(axis=1,keepdims=True)
    def divide(a,b):
        return np.divide(a,b,out=np.zeros_like(a),where=b>0.)
    alignment = divide(u,np.sqrt(stable(radius2)))
    loading = divide(du,np.sqrt(stable(speed2)))
    rotation = divide(abs(u*dv-v*du),stable(radius2))
    return alignment,loading,rotation


def panel(x, keep, deep=True):
    valid = keep & (x.deep==deep)
    ids = np.flatnonzero(valid)
    g = op.groups(x,valid,op.ERAS,deep)[:,ids]
    cells = x.cell[ids]
    w = np.stack([op.weights(cells,z,x.weight) for z in g])
    aligned = x.alignment[ids].real
    return SimpleNamespace(ids=ids,g=g,era=g.argmax(axis=0),w=w,cell=cells,weight=x.weight,
                           year=x.year[ids],region=x.region[cells],
                           hit=aligned>=0.,alignment=aligned,y=x.stress[ids,:,0],
                           u=x.arrow[ids,:,0],step=x.step[ids])


def forcing(x,p,waves=(0,1,2,3),plane=None,floor=.1):
    ids = p.ids
    clock = x.phase[ids][:,:,waves]
    slope = x.per_hour[ids][:,:,waves]
    def project(field,t):
        return np.einsum("ntj,nj->nt",t,field[ids][:,waves]).real
    level,rate = [project(x.cfs,c) for c in (clock,slope)]
    shear,dshear = [project(x.shear,c) for c in (clock,slope)]
    planes = []
    for j in ((0,1) if plane is None else (plane,)):
        cross,dcross = [project(x.transverse[:,j],c) for c in (clock,slope)]
        planes.append(vectors(shear,cross,dshear,dcross,floor))
    direction,loading,turn = np.mean(planes,axis=0)
    # Fixed scales for the response to a kPa and roughly one semidiurnal
    # frequency times a kPa. Use a log transform for rare fast rotations.
    design = np.stack([level/1000.,rate/500.,direction,loading,np.log1p(turn/.5)],axis=2)
    return SimpleNamespace(level=level,rate=rate,shear=shear,dshear=dshear,direction=direction,
                           loading=loading,turn=turn,design=design)


def family(features):
    a = features.design
    return {"level":a[:,:,:1], "rate":a[:,:,:2], "direction":a[:,:,[0,2]], "full":a}


def table(p,z):
    """Weighted means in each half, normalized after splitting."""
    flat = np.broadcast_to(z,p.w.shape)
    w = op.split_weights(p.w,p.hit[:,0])
    return ((w*flat[:,None,:]).sum(axis=-1)/w.sum(axis=-1)).tolist()


def standardize(p,category):
    """Hold category shares constant across eras within each tidal half."""
    w = op.split_weights(p.w,p.hit[:,0])
    w = w/w.sum(axis=2,keepdims=True)
    z = p.y[:,0]
    entries,combined = [],np.zeros((3,2))
    projection = np.zeros_like(combined)
    for key in np.unique(category):
        group = category==key
        sub = w*group
        share = sub.sum(axis=2)
        counts = (sub>0.).sum(axis=2)
        if not counts.all():
            return {"empty_stratum":True}
        mu = (sub @ z)/share
        combined += mu*share.mean(axis=0)
        projection += (sub @ p.u[:,0].real)/share*share.mean(axis=0)
        entries.append({"group":int(key),"counts":counts.tolist(),"shares":share.tolist(),
                        "mu_pa":mu.tolist(),"contrast_pa":op.contrast(mu)})
    return {"strata":entries, "means_pa":combined.tolist(),"contrast_pa":op.contrast(combined),
            "projection":projection.tolist(),"projection_contrast":op.contrast(projection)}


def measured(x,p,f):
    rate = f.rate[:,0]
    td = (x.cfs[p.ids]*x.per_hour[p.ids,0]).real
    variables = {"coulomb_pa":f.level[:,0],"rate_pa_h":rate,"rising":rate>0.,
                 "abs_rate_pa_h":abs(rate),"slip_shear_pa":f.shear[:,0],
                 "helps_slip":f.shear[:,0]>0.,"shear_rate_pa_h":f.dshear[:,0],
                 "slip_alignment":f.direction[:,0],"rate_alignment":f.loading[:,0],
                 "turn_rad_h":f.turn[:,0],"m2_rate_pa_h":td[:,0],"s2_rate_pa_h":td[:,1],
                 "pair_rate_pa_h":td[:,:2].sum(axis=1),"m2_pa":p.y[:,0]}
    out = {k:table(p,v) for k,v in variables.items()}
    out["contrast_pa"] = op.contrast(np.array(out["m2_pa"]))
    parts = {}
    for key,coef in (("shear",x.shear),("solid_normal",.6*x.solid_normal),
                     ("pore",.6*(x.unclamp-x.solid_normal))):
        m = (x.phase[p.ids,:,0]*coef[p.ids,0,None]).real
        mu = np.array(table(p,m[:,0]-m.mean(axis=1)))
        parts[key] = {"means_pa":mu.tolist(), "contrast_pa":op.contrast(mu)}
    if not np.allclose(sum(np.array(v["means_pa"]) for v in parts.values()),out["m2_pa"],
                       rtol=0.,atol=1.e-7):
        raise ValueError("incomplete stress components")
    out["parts"] = parts
    out["counts"] = op.split_weights(p.g,p.hit[:,0]).sum(axis=2).tolist()
    out["max_step_difference_pa_h"] = p.step.max()
    # There can already be asymmetry from the time grid within each half.
    out["rising_reference"] = []
    for wt in p.w:
        out["rising_reference"].append([float((wt @ (half & (f.rate>0.)).sum(axis=1))/
                                              (wt @ half.sum(axis=1))) for half in (p.hit,~p.hit)])
    rising = rate>0.
    helps = f.shear[:,0]>0.
    out["standardized"] = {name:standardize(p,z) for name,z in (
        ("rising",rising),("helps",helps),("joint",2*rising+helps),("positive_shear_rate",f.dshear[:,0]>0.))}
    return out


if __package__:
    from . import loading_stress_rate_models as models
else:
    import loading_stress_rate_models as models


def chart(observed,stable,changing):
    rows = [{"label":"Catalog times","contrast_pa":observed["contrast_pa"],"gain_nats":None}]
    baseline = stable["level"]["uniform_nats"]
    for name,data in (("Stress level",stable["level"]),("Level + rate",stable["rate"]),
                      ("Level + shear direction",stable["direction"]),("Level + rate + direction",stable["full"]),
                      ("All terms by era",changing["full"]),("Stress level by era",changing["level"])):
        rows.append({"label":name,"contrast_pa":data["contrast_pa"],"gain_nats":data["uniform_nats"]-baseline})
    return {**{k:dict(zip(op.HALVES,np.array(observed[k]).T.tolist(),strict=True))
               for k in ("counts","rising","helps_slip")},"rows":rows}


def main_fit(x,p):
    f = forcing(x,p)
    observed = measured(x,p,f)
    a = family(f)
    actual = np.zeros_like(p.y)
    actual[:,0] = 1.
    observed["phase"] = models.phase_by_half(p,actual)
    observed["projection_contrast"] = op.contrast(np.array(table(p,p.u[:,0].real)))
    uniform = np.full_like(p.y,1./p.y.shape[1])
    observed["uniform_contrast_pa"] = op.contrast(models.estimated(p,uniform))
    stable,logs = models.evaluate(p,a,p.region)
    changing,era_logs = models.evaluate(p,a,p.region,True)
    for data,z in ((stable,logs),(changing,era_logs)):
        for k,v in data.items():
            v["phase"] = models.phase_by_half(p,np.exp(z[k]))
    return {"observed":observed,"steady":stable,"by_era":changing,
            "chart":chart(observed,stable,changing),"late":models.late(p,a)}


def year_draws(p, f, observed):
    """Whole years in each era with the same multiplicities for every variable."""
    rng = np.random.default_rng(29173)
    outcomes = {}
    rising,helps = f.rate[:,0]>0.,f.shear[:,0]>0.
    # Resample each cell's events jointly across the tidal halves. A missing
    # stratum invalidates just the estimates needing it.
    for era in range(3):
        mask = p.g[era]
        years, ix = np.unique(p.year[mask],return_inverse=True)
        n = len(years)
        counts = rng.multinomial(n,np.full(n,1./n),op.DRAWS)[:,ix]
        cells = p.cell[mask]
        covered = counts @ (cells[:,None]==np.arange(op.N)).astype(float)
        weight = counts*p.weight[cells]/np.maximum(covered[:,cells],1.)
        hit = p.hit[mask,0]
        for j,half in enumerate((hit,~hit)):
            w = weight*half
            w = op.ratio(w,w.sum(axis=1,keepdims=True))
            def put(k,v):
                if k not in outcomes:
                    outcomes[k] = np.empty((op.DRAWS,3,2))
                outcomes[k][:,era,j] = v
            y = p.y[mask,0]
            put("m2",w @ y)
            projection = p.u[mask,0].real
            put("projection",w @ projection)
            put("rising",w @ rising[mask])
            put("helps_slip",w @ helps[mask])
            for key,category in (("rising",rising),("helps",helps),("joint",2*rising+helps)):
                for q in np.unique(category):
                    sub = w*(category[mask]==q)
                    put((key,int(q),"share"),sub.sum(axis=1))
                    put((key,int(q),"value"),op.ratio(sub @ y,sub.sum(axis=1)))
                    put((key,int(q),"projection"),op.ratio(sub @ projection,sub.sum(axis=1)))
    for k in ("m2","projection","rising","helps_slip"):
        z = outcomes[k]
        observed[k+"_years"] = {"opposition_change":op.ranges(z[:,2,1]-z[:,0,1]),
                                 "contrast":op.ranges(op.contrast(z))}
    for key in ("rising","helps","joint"):
        for field,base,prefix in (("value","m2",""),("projection","projection","projection_")):
            terms = [v.mean(axis=1,keepdims=True)*outcomes[(k[0],k[1],field)]
                     for k,v in outcomes.items() if isinstance(k,tuple) and k[0]==key and k[2]=="share"]
            change = op.contrast(sum(terms))
            observed["standardized"][key][prefix+"years"] = op.ranges(change)
            observed["standardized"][key][prefix+"change_years"] = op.ranges(change-op.contrast(outcomes[base]))


def checks(x,p,f):
    a = f.design
    tests = {"level":a[:,:,:1], "full":a,
             "absolute_rate":np.stack([a[:,:,0],abs(a[:,:,1])],axis=2),
             "turn":a[:,:,[0,4]],"shear_rate_direction":a[:,:,[0,3]],
             "rate_direction":a[:,:,:3],
             "interaction":np.concatenate((a,a*p.alignment[:,:,None]),axis=2),
             "split":np.concatenate((a*p.hit[:,:,None],a*~p.hit[:,:,None]),axis=2)}
    tests["split_level"] = tests["split"][:,:,[0,a.shape[2]]]
    # Allow an arbitrary phase offset on each constituent, without adding
    # the same harmonic derivative columns twice.
    ph = x.raw[p.ids]/1000.
    free = np.concatenate((ph.real,ph.imag),axis=2)
    tests["harmonic"] = free
    tests["harmonic_direction"] = np.concatenate((free,a[:,:,2:]),axis=2)
    for k,kwargs in (("plane_1",{"plane":0}), ("plane_2",{"plane":1}),
                     ("floor_25",{"floor":.25}),("floor_02",{"floor":.02}),
                     ("pair",{"waves":(0,1)}),("no_m2",{"waves":(1,2,3)})):
        tests[k] = forcing(x,p,**kwargs).design
    results = {}
    for changing,key in ((False,"steady"),(True,"by_era")):
        v,logs = models.evaluate(p,tests,p.region,changing)
        for name,penalty in (("weak",.05),("strong",1.)):
            fits,_ = models.evaluate(p,family(f),p.region,changing,penalty)
            v[name] = fits["full"]
        v["beyond_harmonic_nats"] = p.w.mean(axis=0) @ (
            logs["harmonic_direction"][:,0]-logs["harmonic"][:,0])
        v["beyond_split_level_nats"] = p.w.mean(axis=0) @ (
            logs["split"][:,0]-logs["split_level"][:,0])
        results[key] = v
    return results


def run():
    x = read()
    prior = json.loads(PREVIOUS.read_text())
    keep = (x.mw>=5.)&x.quiet
    p = panel(x,keep)
    out = main_fit(x,p)
    f = forcing(x,p)
    year_draws(p,f,out["observed"])
    out["checks"] = checks(x,p,f)
    out["years"] = {}
    out["refit"] = {}
    for changing,key in ((False,"steady"),(True,"by_era")):
        out["years"][key] = models.evaluate(p,family(f),p.year,changing)[0]
        out["refit"][key] = models.refit(p,family(f),changing)
        for k,v in out["refit"][key].items():
            if abs(v["gain_nats"]-out[key][k]["gain_nats"])>1.e-9:
                raise ValueError("calendar zero differs")
    out["samples"] = {}
    for key,condition,deep in (("added",keep&(x.mw<5.5),True),("original",keep&(x.mw>=5.5),True),
                               ("quiet5",(x.mw>=5.)&x.quiet5,True),("no_screen",x.mw>=5.,True),
                               ("shallow",keep,False)):
        sample = panel(x,condition,deep)
        subset = main_fit(x,sample)
        del subset["chart"]
        if deep and abs(subset["observed"]["contrast_pa"]-prior["samples"][key]["contrast_pa"])>1.e-6:
            raise ValueError("changed sensitivity cohort")
        out["samples"][key] = subset
    main = prior["samples"]["expanded"]
    if (not np.allclose(out["observed"]["m2_pa"],np.array([main[k]["means_pa"] for k in op.HALVES]).T,
                        atol=1.e-6,rtol=0.) or not np.array_equal(x.weight,prior["weight"])):
        raise ValueError("original comparison changed")
    actual = main["paired"]["by_cell_pa"]
    out["cells"] = [{"center":center,"weight":x.weight[i],"observed_pa":actual[i],
                     "level_pa":out["steady"]["level"]["by_cell_pa"][i],
                     "full_pa":out["steady"]["full"]["by_cell_pa"][i],
                     "by_era_pa":out["by_era"]["full"]["by_cell_pa"][i]}
                    for i,center in enumerate(prior["centers"])]
    out.update({"events":int(keep.sum()),"deep":len(p.ids),"eras":op.ERAS,"replay_error_pa":x.error,
                "plan_sha256":state.sha(PLAN),"previous_sha256":state.sha(PREVIOUS),
                "checks_sha256":state.sha(state.STUDY/"stress-rate-checks.md")})
    return out


if __name__=="__main__":
    print(json.dumps(run(),indent=2,sort_keys=True,allow_nan=False))
