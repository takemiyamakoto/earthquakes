"""Localized M2 and S2 comparisons at the two 127 E cells."""
from copy import copy
import json

import numpy as np

if __package__:
    from . import loading_seven as seven, loading_east_network as network
    from . import loading_east_resonance as resonance, loading_east_picks as picks
else:
    import loading_seven as seven, loading_east_network as network
    import loading_east_resonance as resonance, loading_east_picks as picks

m,c = seven.m,seven.c
CACHE,STUDY = c.state.CACHE,c.state.STUDY
PLAN = STUDY/"east-plan.md"
PREVIOUS = STUDY/"seven-results.json"
OUTCOMES = ("pa","cosine")


def clean(z):
    return float(z) if np.isfinite(z) else None


def values(v):
    return {key:clean(z) for key,z in zip(OUTCOMES,v,strict=True)}


def measure(p,keep):
    means = c.means(p,keep)
    return values(c.contrasts(means)[0])


def areas(p,both,five):
    full = np.ones(len(both),bool)
    return {"south":both&(p.cell==8),"north":both&(p.cell==10),"both":both,
            "eleven":full,"other_nine":~both,"without_five":both&~five,
            "without_2016":both&(p.year!=2016),"eleven_without_five":~five}


def clock_test(p,mask):
    """One common candidate index per UTC year. Reassign every tidal half."""
    rng = np.random.default_rng(813407)
    w = c.balance(p,mask)[0]
    years = np.unique(p.year[mask])
    shift = rng.integers(0,p.y.shape[1],(c.op.DRAWS,len(years)))
    table = np.zeros((c.op.DRAWS,3,2,3))
    for j,year in enumerate(years):
        ids = np.flatnonzero(mask&(p.year==year))
        samples = shift[:,j]
        for k,h in enumerate((p.hit[ids],~p.hit[ids])):
            weight = w[ids,None]*h
            block = np.stack([weight.sum(axis=0),(weight*p.y[ids]).sum(axis=0),
                              (weight*p.u[ids].real).sum(axis=0)],axis=1)
            table[:,p.era[ids[0]],k] += block[samples]
    stats = c.contrasts(c.op.ratio(table[...,1:],table[...,:1]))
    actual = measure(p,mask)
    out = {}
    for j,name in enumerate(OUTCOMES):
        z = stats[np.isfinite(stats[:,j]),j]
        out[name] = dict(**c.op.ranges(z),tail=(1+int((abs(z)>=abs(actual[name])-1.e-10).sum()))/
                         (len(z)+1) if actual[name] is not None else None)
    return out


def historical(p,both,five):
    draws = m.mix.calendars(p)
    summaries,sim = {},{}
    for k,mask in areas(p,both,five).items():
        result,sim[k] = c.sample(p,mask.astype(float),draws)
        result["clock"] = clock_test(p,mask)
        summaries[k] = result
    for a,b in (("without_five","both"),("without_2016","both"),("eleven_without_five","eleven")):
        delta = sim[a]-sim[b]
        summaries[a]["change_years"] = {key:c.op.ranges(v) for key,v in zip(OUTCOMES,delta.T,strict=True)}
    return summaries


def coefficients(x,p,both,ocean):
    rows = ocean["targets"]
    ids = p.ids[both]
    numbered = ("time","lat","lon","depth","mw")
    if not np.allclose([[r[k] for k in numbered] for r in rows],
                       np.stack([getattr(x,k)[ids] for k in numbered],axis=1),rtol=0.,atol=1.e-8):
        raise ValueError("different receiver panel")
    fields = set(rows[0])-set(numbered)-{"center"}
    z = {k:c.op.m2.complex_pair([r[k] for r in rows]) for k in fields}
    if not (np.allclose(z["base"],x.cfs[ids,:2],rtol=0.,atol=1.e-7) and
            np.allclose(z["base"],z["near"]+z["middle"]+z["far"],rtol=0.,atol=1.e-7)):
        raise ValueError("changed tractions or inconsistent annular sum")
    z["no_near"] = z["middle"]+z["far"]
    z["only_local"] = z["near"]+z["middle"]
    return z


def projected(x,p,both,five,coef):
    q = copy(p)
    y,u,hit = seven.tides.resolve(x.phase[p.ids[both],:,:2],coef)
    q.y,q.u = p.y[:,:1].copy(),p.u[:,:1].copy()
    q.y[both,0],q.u[both,0] = y,u
    q.hit = p.hit[:,:1].copy()
    scopes = areas(q,both,five)
    # A restricted receiver comparison must also restrict the local part
    # of the eleven-cell calculation. Keep all nine other cells unchanged.
    scopes["eleven"] = ~np.isin(p.cell,[8,10])|both
    def comparisons():
        return {key:measure(q,mask) for key,mask in scopes.items()
                if key in ("south","north","both","eleven","without_five")}
    fixed = comparisons()
    q.hit[both,0] = hit
    updated = comparisons()
    return dict(changed_half=int((hit!=p.hit[both,0]).sum()),fixed=fixed,reassigned=updated,
                five_opposing=int((five&~q.hit[:,0]).sum()),
                five_negative=int((q.u[five,0].real<0.).sum()),
                five_cosine=q.u[five,0].real.mean(),five_pa=q.y[five,0].mean())


def change(a,b):
    """Complex angular change on the shortest arc. Coefficients are in Pa."""
    d = np.abs(np.angle(a*b.conj(),deg=True))
    return dict(phase_median_deg=np.median(d,axis=0).tolist(),phase_max_deg=d.max(axis=0).tolist(),
                median_pa=np.median(abs(a-b),axis=0).tolist(),max_pa=abs(a-b).max(axis=0).tolist(),
                relative_rms=np.sqrt((abs(a-b)**2).sum(axis=0)/(abs(b)**2).sum(axis=0)).tolist())


def diagnostics(x,p,both,five,z,water):
    lab = x.center[p.cell[both],0]
    tests = {}
    for key in ("base","refined","local_phase","local_amp","local_both","flat_both","flat_phase",
                "flat_amp","no_near","only_local","far","host","uniform"):
        tests[key] = projected(x,p,both,five,z[key])
    for j in range(len(water["sites"][0]["runs"])):
        for field in ("model_to_got","smooth_to_got","smooth_to_model"):
            adjusted = z["base"].copy()
            for s in water["sites"]:
                run = s["runs"][j]
                ratio = np.array([complex(*run[h][field]) for h in ("M2","S2")])
                local = lab==s["lat"]
                adjusted[local] += (ratio-1.)*z["near"][local]
            name = f"{field}_{run['half_width_deg']}_{run['drag_hours']}"
            tests[name] = projected(x,p,both,five,adjusted)
            tests[name]["change"] = change(adjusted,z["base"])
    effects = {}
    for center in (2,6):
        g = lab==center
        parts = {}
        for k in ("near","middle","far"):
            r = z[k][g]/z["base"][g]
            parts[k] = dict(median_in_phase=np.median(r.real,axis=0).tolist(),
                            median_magnitude=np.median(abs(r),axis=0).tolist())
        effects[str(center)] = dict(parts=parts,changes={
            k:change(z[k][g],z["base"][g]) for k in ("refined","local_phase","local_amp",
                                                       "local_both","no_near","only_local","uniform")})
    return tests,effects


def elasticity(x,p,both,five,z):
    src = json.loads((CACHE/"east-fem.json").read_text())
    if not np.allclose(src["times"],x.time[p.ids[both]],atol=1.e-8,rtol=0.):
        raise ValueError("different elastic receivers")
    v = {k:c.op.m2.complex_pair(a) for k,a in src["coefficients"].items()}
    tests = {k:projected(x,p,both,five,a) for k,a in v.items()}
    comparisons = {"uniform_reference":(v["uniform"],z["uniform"]),
                   "mesh":(v["fine"],v["slab"]),"domain":(v["wide"],v["slab"]),
                   "lateral":(v["crust"],v["layered"]),"slab_jump":(v["slab"],v["crust"]),
                   "combined":(v["slab"],v["layered"]),"inertia":(v["dynamic"],v["slab"]),
                   "original":(v["slab"],z["base"])}
    details = {key:change(a,b) for key,(a,b) in comparisons.items()}
    return dict(diagnostics=src["diagnostics"],changes=details,tests=tests),v


def inputs():
    x = c.mag.read()
    p = c.mag.sr.panel(x,(x.mw>=5.)&x.quiet&(x.time>=m.com.START+7.))
    records = m.com.catalog()
    e = m.windows.edges(records,np.column_stack([x.time,x.lat,x.lon,x.depth])[p.ids])
    _,_,case = seven.selection(p,e)
    both = np.isin(p.cell,[8,10])
    if not np.array_equal(x.center[[8,10]],network.SITES) or both.sum()!=80 or (both&case).sum()!=5:
        raise ValueError("unexpected local cells")
    return x,p,records,e,both,both&case


def equipped(x,p,both,five,records,e,station):
    """Every UTC date touched by the preceding week must have high coverage."""
    days,tern,dav,_ = np.asarray(station.daily())
    if not np.all(np.diff(days)==1):
        raise ValueError("daily coverage has gaps")
    day = np.floor(x.time[p.ids])
    ok = both&(day>=days[0]+7)&(day<=days[-1])
    ix = (day-days[0]).astype(int).clip(7,len(days)-1)
    lower = np.minimum(tern,dav)
    complete = np.min(lower[ix[:,None]-np.arange(8)],axis=1)
    def cohort(mask):
        v = {}
        for label,sub in (("opposing",~p.hit[:,0]),("reinforcing",p.hit[:,0])):
            v[label] = {}
            for suffix,z in (("all",mask&sub),("flagged",mask&sub&m.windows.masks(e)["small"]),
                             ("others",mask&sub&~m.windows.masks(e)["small"])):
                v[label][suffix] = seven.summary(p,z)
        return v
    out = {"available":cohort(ok),"high":cohort(ok&(complete>=.99)),
           "high_no_2016":cohort(ok&(complete>=.99)&(p.year!=2016))}
    # Compare reporting rates by coverage within the original cell boundaries.
    _,lat,lon,z,mag = records.T
    local = np.isin(np.floor(lat+.5),[2,6])&(np.floor(lon+.5)==127)&(z>70)&(z<=150)
    indices = (np.floor(records[local,0])-days[0]).astype(int)
    n = ((indices>=0)&(indices<len(days)))
    small = (mag[local]>=4.)&(mag[local]<4.75)
    by_day = np.bincount(indices[n&small],minlength=len(days))
    def rate(mask):
        return dict(days=int(mask.sum()),small=int(by_day[mask].sum()),
                    annual=365.25*by_day[mask].mean() if mask.any() else None)
    out["reporting"] = dict(high=rate(lower>=.99),other=rate(lower<.99))
    out["eligible_cases"] = int((ok&five).sum())
    return out


def case_table(x,p,both,five,z,volume):
    prior = json.loads(PREVIOUS.read_text())["cases"]
    site = np.flatnonzero(both)
    shift = {"no_local_pattern":z["local_both"],"no_local_load":z["far"],
             "layered":volume["layered"],"slab":volume["slab"],"fine":volume["fine"],
             "dynamic":volume["dynamic"]}
    rows = []
    for j in np.flatnonzero(five[both]):
        i = site[j]
        day = str(np.datetime64(int(x.time[p.ids[i]]),"D"))
        old, = [r for r in prior if r["date"]==day]
        if not np.isclose(old["cosine"],p.u[i,0].real):
            raise ValueError("case phase changed")
        v = dict(case=old["label"],date=day,center=old["center"],cosine=old["cosine"],
                 separation_deg=old["separation_deg"],pa=old["m2_pa"])
        for key,coef in shift.items():
            y,u,hit = seven.tides.resolve(x.phase[p.ids[i],:,:2],coef[j:j+1])
            v[key] = dict(cosine=u[0].real,opposing=bool(~hit[0]),pa=y[0],
                          shift_deg=np.angle(coef[j,0]/z["base"][j,0],deg=True))
        rows.append(v)
    return rows


def run():
    if __package__:
        from . import loading_east_uptime as uptime, loading_east_checks as checks
    else:
        import loading_east_uptime as uptime, loading_east_checks as checks
    x,p,records,e,both,five = inputs()
    ocean = json.loads((CACHE/"east.json").read_text())
    z = coefficients(x,p,both,ocean)
    past = historical(p,both,five)
    previous = json.loads(PREVIOUS.read_text())["samples"]["base"]
    if not np.allclose([past["eleven"][k] for k in ("projection","pa")],
                       [previous["projection"],previous["pa"]],rtol=0.,atol=1.e-7):
        raise ValueError("eleven-site result changed")
    water = resonance.compare()
    tests,effects = diagnostics(x,p,both,five,z,water)
    elastic,v = elasticity(x,p,both,five,z)
    cases = case_table(x,p,both,five,z,v)
    quality = network.compare(x,p,records,e)
    arrivals = picks.compare()
    # Reconcile exact neighbors independently of the product ordering.
    linked = np.flatnonzero((e.week==0)&(e.m>=4.)&(e.m<4.75)&both[e.row])
    for link,item in zip(linked,arrivals["events"],strict=True):
        origin = str(np.datetime64(int(records[e.source[link],0]),"D"))
        i = e.row[link]
        label = next((r["case"] for r in cases if r["date"]==str(np.datetime64(int(x.time[p.ids[i]]),"D"))),None)
        if (origin!=item["origin_day"] or item["case"]!=label or
                not np.isclose(item["magnitude"]["value"],e.m[link],rtol=0.,atol=.051)):
            raise ValueError("different historical neighbor")
    return dict(checks_sha256=c.state.sha(STUDY/"east-checks.md"),
                origin=checks.origin_check(x,p,both,five,records,e),
                influence=checks.influence(p,both,five),
                sensitivity=checks.physics(x,p,both,five,z,v,projected),
                plan_sha256=c.state.sha(PLAN),previous_sha256=c.state.sha(PREVIOUS),
                panel_sha256=c.state.sha(CACHE/"east.json"),history=past,sites=ocean["references"],
                tests=tests,annuli=effects,ocean=water,elastic=elastic,cases=cases,
                network=quality,picks=arrivals,uptime=uptime.compare(),
                coverage=equipped(x,p,both,five,records,e,uptime))


if __name__=="__main__":
    print(json.dumps(run(),indent=2,sort_keys=True,allow_nan=False))
