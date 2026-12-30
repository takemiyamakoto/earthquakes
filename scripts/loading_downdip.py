"""Geographic replication of the down-dip and small-neighbor comparisons."""
import json
from types import SimpleNamespace

import numpy as np

if __package__:
    from . import loading_seven as seven, loading_downdip_history as history
else:
    import loading_seven as seven, loading_downdip_history as history

c,m = seven.c,seven.m
SOURCE = c.state.CACHE/"downdip.json"
PREVIOUS = c.state.STUDY/"seven-results.json"
PLAN = c.state.STUDY/"downdip-plan.md"
GRIDS = ("hal","ker","phi","sco","sol","sum","van")


def geography(lat,lon,centers):
    centers = np.asarray(centers)
    radial = m.cov.frame(lat,lon)[:,0]
    d = 6371.*np.arccos(np.clip((radial @ m.cov.frame(*centers.T)[:,0].T).max(axis=1),-1.,1.))
    cell = np.column_stack([np.floor(lat+.5),(np.floor(lon+.5)+180)%360-180]).astype(int)
    original = (cell[:,None,:]==centers).all(axis=2).any(axis=1)
    return original,d,np.unique(cell,axis=0,return_inverse=True)[1]


def read():
    rows = json.loads(SOURCE.read_text())["targets"]
    def field(key):
        return np.asarray([v[key] for v in rows])
    x = SimpleNamespace(**{key:field(key) for key in
                           ("time","year","lat","lon","depth","mw","free","quiet5","fault","planes","overlap")})
    if (not field("quiet").all() or not np.array_equal(x.year,np.floor(x.time).astype("datetime64[D]")
                                                     .astype("datetime64[Y]").astype(int)+1970)):
        raise ValueError("unexpected centroid year or nonquiet target")
    prior = json.loads(PREVIOUS.read_text())
    x.original,x.km,x.cell = geography(x.lat,x.lon,[s["center"] for s in prior["sites"]])
    slab = [v["slab"] or {} for v in rows]
    x.slab = np.array([s.get("id","") for s in slab])
    x.dip,x.offset = [np.array([s.get(k,np.nan) for s in slab]) for k in ("dip_deg","offset_km")]
    x.t,x.p = np.array([s.get("down_dip_angles_deg") or [np.nan,np.nan] for s in slab]).T
    x.alignment = np.cos(np.deg2rad(x.t))**2-np.cos(np.deg2rad(x.p))**2
    x.extension = x.t<x.p
    x.frame = np.isfinite(x.alignment)&~x.overlap
    complex_pair = c.op.m2.complex_pair
    coef = complex_pair(field("response"))
    if not np.allclose(coef,complex_pair(field("shear"))+.6*complex_pair(field("unclamp")),atol=1.e-7,rtol=0.):
        raise ValueError("Coulomb coefficient changed")
    x.amp = abs(coef[:,0])
    x.valid = (abs(coef)>0.).all(axis=1)
    clock = complex_pair(field("times").reshape(len(rows),127,2,2))
    lunar,solar = (clock*coef[:,None,:]).transpose(2,0,1)
    x.oppositions = (lunar*solar.conj()).real<0.
    x.phases = np.divide(lunar.real,abs(lunar),out=np.full(lunar.shape,np.nan),where=abs(lunar)>0.)
    x.excess = lunar.real-lunar.real.mean(axis=1,keepdims=True)
    x.cos,x.pa,x.opp = (v[:,0] for v in (x.phases,x.excess,x.oppositions))
    x.external = x.frame&x.valid&(x.km>700.)&~np.isin(x.slab,GRIDS)
    x.era = np.searchsorted([2000,2014],x.year,side="right")
    return x


def neighbors(x):
    e = m.windows.edges(m.com.catalog(),np.column_stack([x.time,x.lat,x.lon,x.depth]))
    flags = m.windows.masks(e)
    x.small = flags["small"]
    x.literal = flags["literal"]
    x.repeat = flags["repeat"]
    x.weeks = m.windows.counts(e,(e.m>=4.)&(e.m<4.75))>0
    if not np.array_equal(x.weeks[:,0],x.small):
        raise ValueError("different ComCat windows")
    h = history.calculate(x)
    x.stress,x.short,x.far = [v.mean(axis=1) for v in (h.decade,h.year,h.far)]
    x.used,x.year_used,x.omitted = h.used,h.year_used,h.omitted
    x.positive = (h.decade>0.).all(axis=1)
    x.negative = (h.decade<0.).all(axis=1)


def replay(x):
    """Check the entire overlapping panel, then independently recover the seven."""
    old = json.loads(PREVIOUS.read_text())
    rows = json.loads((c.state.CACHE/"opposition.json").read_text())["targets"]
    targets = [r for r in rows if r["quiet"] and r["mw"]>=5. and r["time"]>=m.com.START+7. and r["depth"]>70.]
    i = x.original
    clock = c.op.m2.complex_pair(np.array([r["times"] for r in targets]).reshape(len(targets),127,4,2))
    raw = clock*c.op.m2.complex_pair([r["response"] for r in targets])[:,None,:]
    if (i.sum()!=272 or not np.allclose([r["time"] for r in targets],x.time[i],atol=1.e-8,rtol=0.)
            or not np.allclose(x.phases[i],c.op.m2.unit(raw[:,:,0]).real,atol=1.e-9,rtol=0.)
            or not np.allclose(x.excess[i],raw[:,:,0].real-raw[:,:,0].real.mean(axis=1,keepdims=True),
                               atol=1.e-7,rtol=0.)
            or not np.array_equal(x.oppositions[i],(raw[:,:,0]*raw[:,:,1].conj()).real<0.)
            or not set(x.slab[i])<=set(GRIDS)|{""}):
        raise ValueError("eleven-cell benchmark changed")
    case = i&x.small&x.opp&(x.era==2)
    for k,r in zip(np.flatnonzero(case),old["cases"],strict=True):
        if (str(np.datetime64("1970-01-01")+np.timedelta64(int(x.time[k]),"D"))!=r["date"]
                or not np.allclose([x.cos[k],x.pa[k],x.t[k],x.p[k],x.stress[k]],
                    [r["cosine"],r["m2_pa"],*r["slab"]["down_dip_angles_deg"],np.mean(r["history"]["decade_kpa"])],
                    atol=1.e-7,rtol=0.)):
            raise ValueError("seven-case benchmark changed")
    return case


def panel():
    x = read()
    neighbors(x)
    x.cases = replay(x)
    return x


def coverage(x):
    good = x.frame&x.valid
    distant = good&(x.km>700.)
    ext = x.external
    return dict(n=len(ext),original=int(x.original.sum()),overlap=int(x.overlap.sum()),
                no_grid=int(((x.slab=="")&~x.overlap).sum()),
                flat=int(((x.slab!="")&~x.frame).sum()),no_tide=int((x.frame&~x.valid).sum()),
                nearby=int((good&~distant).sum()),original_grid=int((distant&~ext).sum()),
                external=int(ext.sum()),grids=len(np.unique(x.slab[ext])),cells=len(np.unique(x.cell[ext])),
                no_decade=int((ext&(x.used==0)).sum()),no_year=int((ext&(x.year_used==0)).sum()),
                sources=int(x.used[ext].sum()),omitted=int(x.omitted[ext].sum()))


def analyze(x):
    if __package__:
        from . import loading_downdip_stats as s, loading_downdip_pairs as pairs, loading_downdip_seven as analogue
    else:
        import loading_downdip_stats as s, loading_downdip_pairs as pairs, loading_downdip_seven as analogue

    ext,late = x.external,x.external&(x.era==2)
    orig = x.original&(x.era==2)&x.frame&x.valid
    if (ext&x.original).any() or (x.t[ext]==x.p[ext]).any():
        raise ValueError("ambiguous or overlapping comparison")
    inference = s.inference(x,late)
    primary = s.observed(x,late)
    for k,entry in inference.items():
        for key in s.OUTCOMES:
            if not np.isclose(primary[k][key],entry[key]["value"]):
                raise ValueError("inconsistent contrasts")
    samples = {"external":late,"no_2016":late&(x.year!=2016),"2016":late&(x.year==2016),
               "early":ext&(x.era==0),"middle":ext&(x.era==1),
               "original":orig,"original_no_seven":orig&~x.cases,"original_no_2016":orig&(x.year!=2016),
               "same_grid_distant":(x.era==2)&(x.km>700.)&~ext&x.frame&x.valid,
               "mw55":late&(x.mw>=5.5),"quiet5":late&x.quiet5,"strong":late&(x.amp>=100.),
               "dip10":late&(x.dip>=10.),"in_slab":late&(x.offset>=0.)&(x.offset<50.),
               "t30":late&(x.t<=30.),"t45":late&(x.t<=45.),"both_positive":late&x.positive,
               "both_negative":late&x.negative,"single":late&~x.repeat}
    screens = {k:s.observed(x,v) for k,v in samples.items()}
    screens["literal"] = s.observed(x,late,x.literal)
    grid = {}
    for key in np.unique(x.slab[ext]):
        g = late&(x.slab==key)
        omit = s.observed(x,late&~g)
        grid[str(key)] = dict(total=int((ext&(x.slab==key)).sum()),n=int(g.sum()),
                              population=s.population(x,g),omit={k:omit[k] for k in
                              ("all_opposing","t_closer_opposing","all_gap","t_closer_gap","interaction")})
    placebo = []
    for week in range(1,x.weeks.shape[1]):
        row = s.observed(x,late,x.weeks[:,week])
        placebo.append({k:row[k] for k in ("all_opposing","t_closer_opposing","all_gap","t_closer_gap","interaction")})
    yearly = {str(y):s.population(x,late&(x.year==y)) for y in np.unique(x.year[late])}
    comparison = late&x.opp&x.small
    return dict(coverage=coverage(x),sets=analogue.subsets(x,comparison),
                analogues=analogue.analogues(x,comparison),no_stress=analogue.analogues(x,comparison,False),
                population={k:s.population(x,v) for k,v in samples.items()},
                checks_sha256=c.state.sha(c.state.STUDY/"downdip-checks.md"),
                previous_sha256=c.state.sha(PREVIOUS),plan_sha256=c.state.sha(PLAN),
                grid=grid,yearly=yearly,screens=screens,tests=inference,
                trend=s.trend(x,late),era_trend=s.trend(x,ext&(x.era!=1),era=True),
                pairs=pairs.compare(x,late),placebo=placebo,
                endpoints={k:s.endpoints(x,ext,v) for k,v in
                           (("pooled",np.zeros_like(x.year)),("slab",x.slab),("cell",x.cell))})


if __name__=="__main__":
    print(json.dumps(analyze(panel()),indent=2,sort_keys=True,allow_nan=False))
