"""Individual diagnostics for the seven late opposing earthquakes with M4 neighbors."""
import json

import numpy as np

if __package__:
    from . import loading_seven_fit as fit, loading_m4 as m, loading_seven_history as history
    from . import loading_seven_match as match, loading_seven_tides as tides
else:
    import loading_seven_fit as fit, loading_m4 as m, loading_seven_history as history
    import loading_seven_match as match, loading_seven_tides as tides

c = m.c
SOURCE = c.state.CACHE/"seven.json"
PREVIOUS = c.state.STUDY/"m4-results.json"
PLAN = c.state.STUDY/"seven-plan.md"
FAULT = ("reverse","normal","strike-slip","mixed")


def read(x,p):
    src = json.loads(SOURCE.read_text())
    targets = src["targets"]
    expected = json.loads(c.mag.SOURCE.read_text())["targets"]
    if (src["panel_sha256"]!=c.state.sha(c.op.SOURCE)
            or [r["index"] for r in targets]!=[r["index"] for r in expected]
            or not np.allclose([r["time"] for r in targets],x.time,rtol=0.,atol=1.e-8)
            or not np.allclose([r["planes"] for r in targets],[r["planes"] for r in expected],
                               rtol=0.,atol=1.e-8)
            or not np.array_equal([r["fault"] for r in targets],x.fault)
            or not np.array_equal([r["free_depth"] for r in targets],x.free)):
        raise ValueError("different receiver panel")
    return [targets[i] for i in p.ids]


def selection(p,e):
    flags = m.windows.masks(e)
    small = flags["small"]
    pool = p.g[-1]&~p.hit[:,0]
    case = pool&small
    if (len(small)!=272 or small.sum()!=23 or pool.sum()!=54 or case.sum()!=7
            or not np.array_equal(small,flags["literal"]) or (case&~flags["one"]).any()):
        raise ValueError("different M4 comparison")
    return small,pool,case


def samples(p,small,case):
    samples = m.contrasts(p,{"seven":case,"others":small&~case,"small":small},m.mix.calendars(p))
    prior = json.loads(PREVIOUS.read_text())["samples"]
    for k in ("base","small"):
        if samples[k]["n"]!=prior[k]["n"] or any(
                abs(samples[k][name]-prior[k][name])>1.e-7 for name in match.KEYS):
            raise ValueError("M4 benchmark changed")
    return samples


def summary(p,g):
    y = p.u[g,0]
    return dict(n=len(y),negative=int((y.real<0).sum()),
                mean_cos=y.real.mean() if len(y) else None,
                mean_pa=p.y[g,0].mean() if len(y) else None,
                strength=abs(y.mean()) if len(y) else None)


def sites(x,p,case):
    result = []
    for k in range(len(p.weight)):
        here = p.cell==k
        a,b = [g&here&~p.hit[:,0] for g in (p.g[0],p.g[-1])]
        result.append(dict(center=x.center[k].tolist(),cases=int((case&here).sum()),
                           early=summary(p,a),late=summary(p,b),other_late=summary(p,b&~case)))
    return result


def neighbor(i,k,e,records,targets,earlier):
    src = records[e.source[k]]
    base = m.cov.frame(*np.stack([src[1:3],targets[i,1:3]]).T)[:,0]
    return dict(mag=src[4],hours=e.lag[k]*24.,
                km=6371.*np.arccos(np.clip(base[0] @ base[1],-1.,1.)),
                depth_gap_km=abs(src[3]-targets[i,3]),earlier_12_weeks=int(earlier[i]))


def steps(h,i,finite,without_core):
    checks = np.concatenate([h.decade[i],h.far[i],h.year[i]])
    return dict(decade_kpa=h.decade[i].tolist(),year_kpa=h.year[i].tolist(),
                far_kpa=h.far[i].tolist(),finite_kpa=finite.tolist(),
                finite_without_core_kpa=without_core.tolist(),
                same_sign=bool((checks>0.).all() or (checks<0.).all()),
                peak_kpa=h.peak[i],peak_days=h.peak_days[i],recent_days=h.recent_days[i],
                used=int(h.used[i]),omitted=int(h.omitted[i]),omitted_large=int(h.omitted_large[i]),
                year_used=int(h.year_used[i]),far_used=int(h.far_used[i]))


def run():
    x = c.mag.read()
    p = c.mag.sr.panel(x,(x.mw>=5.)&x.quiet&(x.time>=m.com.START+7.))
    rows = read(x,p)
    targets = np.column_stack([x.time,x.lat,x.lon,x.depth])[p.ids]
    records = m.com.catalog()
    e = m.windows.edges(records,targets)
    small,pool,case = selection(p,e)
    scores = samples(p,small,case)
    earlier = m.windows.counts(e,(e.m>=4.)&(e.m<4.75))[:,1:].sum(axis=1)
    if not e.valid[pool].all():
        raise ValueError("missing earlier weeks")
    h = history.calculate(x,p)
    finite = history.finite(x,p,case)
    retained = history.finite(x,p,case,include_core=False)
    checks,tide = tides.evaluate(x,p,case,rows)
    matches = match.similar(x,p,case,pool)
    effects = match.contributions(p,case)
    normal = c.mag.data(x,p).normal_m2[:,0]
    links = [np.flatnonzero((e.row==i)&(e.week==0)&(e.m>=4.)&(e.m<4.75)).item()
             for i in np.flatnonzero(case)]
    bounds = history.small_sources(x,p.ids[case],records[e.source[links]])
    cases = []
    for k,i in enumerate(np.flatnonzero(case)):
        r,j = rows[i],p.ids[i]
        s = r["slab"]
        if s is None or r["overlap"]:
            raise ValueError("case has no unique slab reference")
        slab = {name:s[name] for name in ("id","dip_deg","depth_km","offset_km","angles_deg","down_dip_angles_deg")}
        cases.append(dict(label=chr(65+k),date=r["date"],center=x.center[p.cell[i]].tolist(),
                          mw=round(x.mw[j],1),depth_km=x.depth[j],free_depth=r["free_depth"],
                          fault=FAULT[x.fault[j]],dips_deg=[v[1] for v in r["sdr"]],slab=slab,
                          neighbor={**neighbor(i,links[k],e,records,targets,earlier),**bounds[k]},
                          history=steps(h,i,finite[k],retained[k]),
                          separation_deg=np.rad2deg(np.arccos(np.clip(p.alignment[i,0],-1.,1.))),
                          phase_hours=c.op.m2.hours(p.u[i,0]),cosine=p.u[i,0].real,
                          m2_pa=p.y[i,0],normal_pa=normal[i],shear_pa=p.y[i,0]-normal[i],
                          tides=tide[i],peer_match=matches.get(i),**effects[k]))
    groups = {name:summary(p,g) for name,g in {
        "cases":case,"others":pool&~case,"local_others":pool&~case&np.isin(p.cell,p.cell[case]),
        "late_reinforcing":p.g[-1]&small&~pool,"early_middle":small&~p.g[-1]}.items()}
    return dict(fits=fit.evaluate(x,p,rows,h,case),
                years=match.year_check(p,case),checks_sha256=c.state.sha(c.state.STUDY/"seven-checks.md"),
                plan_sha256=c.state.sha(PLAN),previous_sha256=c.state.sha(PREVIOUS),cases=cases,
                samples=scores,sites=sites(x,p,case),groups=groups,tides=checks,
                controls=match.controls(x,p,rows,h,case,pool,earlier))


if __name__=="__main__":
    print(json.dumps(run(),indent=2,sort_keys=True,allow_nan=False))
