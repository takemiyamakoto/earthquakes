"""Which M4.0–4.7 records change the eleven-cell M2 comparison?"""
import json

import numpy as np

if __package__:
    from . import loading_clusters as c, loading_cluster_comcat as com, loading_magnitude_mix as mix
    from . import loading_m4_coverage as cov, loading_m4_windows as windows
    from . import loading_m4_activity as activity, loading_m4_quality as quality
else:
    import loading_clusters as c, loading_cluster_comcat as com, loading_magnitude_mix as mix
    import loading_m4_coverage as cov, loading_m4_windows as windows
    import loading_m4_activity as activity, loading_m4_quality as quality

PLAN = c.state.STUDY/"m4-plan.md"
PREVIOUS = c.state.STUDY/"clusters-results.json"


def contrasts(p,flags,draws):
    original,base = c.sample(p,np.ones(len(p.ids)),draws)
    samples = {"base":original}
    for k,v in flags.items():
        samples[k],_ = c.sample(p,~v,draws,base)
    return samples


def check_prior(samples):
    old = json.loads(PREVIOUS.read_text())["comcat"]["screens"]
    for a,b in (("base","baseline"),("any","close4"),("large","close48")):
        if samples[a]["n"]!=old[b]["n"] or any(
                abs(samples[a][k]-old[b][k])>1.e-7 for k in ("pa","projection")):
            raise ValueError("previous ComCat comparison changed")


def influence(x,p,e,mask):
    use = (e.week==0)&(e.m<4.75)
    rows = e.row[use]
    n = windows.counts(e,(e.m<4.75))[:,0]
    out = {"unique_sources":len(np.unique(e.source[use])),"links":len(rows),"max_count":int(n.max()),
           "flagged_by_era":(p.g&mask).sum(axis=1).tolist(),
           "flagged_by_half":c.op.split_weights(p.g&mask,p.hit[:,0]).sum(axis=2).tolist(),
           "lag_hours_median":float(np.median(24.*e.lag[use])),
           "flagged_by_cell":np.bincount(p.cell[mask],minlength=len(x.center)).tolist()}
    for name,key in (("cell",p.cell),("region",p.region),("year",p.year)):
        groups = np.unique(key)
        keep = key[None,:]!=groups[:,None]
        base = c.contrasts(c.means(p,keep))
        after = c.contrasts(c.means(p,keep&~mask))
        out[name] = {"omitted":groups.tolist(),"pa_change":(after-base)[:,0].tolist(),
                     "projection_change":(after-base)[:,1].tolist(),"remaining":after.tolist()}
    return out


def chart(s):
    eras = []
    for name,v in zip(("1990–99","2000–13","2014–25"),s["coverage"]["inside"],strict=True):
        low,high,large = np.array(v["counts"])/v["years"]
        eras.append(dict(era=name,low=low,high=high,large=large,mc=v["mc"]))
    rows = []
    for key,label in (("base","All targets"),("small","Exclude M4.0–4.7"),("low","Exclude M4.0–4.3"),
                      ("high","Exclude M4.4–4.7"),("large","Exclude M≥4.8"),("any","Exclude all M≥4")):
        v = s["samples"][key]
        rows.append(dict(label=label,n=v["n"],pa=v["pa"],projection=v["projection"],
                         pa_range=v["pa_years"]["central_95"],projection_range=v["projection_years"]["central_95"]))
    return dict(eras=eras,rows=rows)


def run():
    x = c.mag.read()
    p = c.mag.sr.panel(x,(x.mw>=5.)&x.quiet&(x.time>=com.START+7.))
    targets = np.column_stack([x.time,x.lat,x.lon,x.depth])[p.ids]
    records = com.catalog()
    e = windows.edges(records,targets)
    flags = windows.masks(e)
    for key,args in (("depth10",dict(dz=10.)),("depth50",dict(dz=50.)),
                     ("unbounded",dict(dz=np.inf)),("hour",dict(minutes=60.))):
        flags[key] = windows.masks(windows.edges(records,targets,**args))["small"]
    draws = mix.calendars(p)
    samples = contrasts(p,flags,draws)
    check_prior(samples)
    stats,inside,region = cov.coverage(x,records)
    meta = quality.compare(x.center)
    if (meta["joined"]!=int(inside.sum()) or
            not np.array_equal([v["n"] for v in meta["small"]],inside[:,:,:2].sum(axis=(0,2)))):
        raise ValueError("magnitude and metadata cohorts disagree")
    events = np.array(json.loads(c.SOURCE.read_text())["events"])
    quiet = windows.quiet_windows(targets,events)
    after_large = c.contrasts(c.means(p,draws*~flags["large"]))
    incremental = c.contrasts(c.means(p,draws*~flags["any"]))-after_large
    out = {"checks_sha256":c.state.sha(c.state.STUDY/"m4-checks.md"),
           "quiet_weeks":windows.screened_weeks(p,e,draws,quiet),
           "increment":{name:dict(change=samples["any"][name]-samples["large"][name],
                                  **c.op.ranges(incremental[:,j])) for j,name in enumerate(("pa","projection"))},
           "plan_sha256":c.state.sha(PLAN),"previous_sha256":c.state.sha(PREVIOUS),
           "stations_sha256":c.state.sha(cov.STATIONS),"coverage":stats,"quality":meta,
           "samples":samples,"influence":influence(x,p,e,flags["small"]),
           "week":windows.matched_weeks(p,e,draws),
           "thin":windows.thinning(p,e,records,inside,region,x),
           "control":mix.screen_change(p,c.mag.data(x,p),draws,~flags["small"]),
           "activity":activity.compare(x,p,flags["small"])}
    out["chart"] = chart(out)
    return out


if __name__=="__main__":
    print(json.dumps(run(),indent=2,sort_keys=True,allow_nan=False))
