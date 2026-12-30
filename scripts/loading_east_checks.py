"""Follow-ups on geography, nearly cancelled harmonics and individual cases."""
import numpy as np

if __package__:
    from . import loading_m4 as m
else:
    import loading_m4 as m


def distance(a,b):
    return 6371.*np.arccos(np.clip(b @ a,-1.,1.))


def match(targets,records):
    """USGS origins near larger GCMT centroids, no depth or tidal criteria."""
    radial = m.cov.frame(targets[:,1],targets[:,2])[:,0]
    indices = np.full(len(targets),-1,int)
    ambiguous = 0
    for i,row in enumerate(targets):
        start = np.searchsorted(records[:,0],row[0]-90./86400.)
        end = np.searchsorted(records[:,0],row[0]+90./86400.,side="right")
        subset = np.flatnonzero(records[start:end,4]>=4.8)+start
        if len(subset):
            r = m.cov.frame(records[subset,1],records[subset,2])[:,0]
            candidates = subset[distance(radial[i],r)<=150.]
            if len(candidates)==1:
                indices[i] = candidates[0]
            elif len(candidates)>1:
                ambiguous += 1
    valid = indices>=0
    if len(np.unique(indices[valid]))!=valid.sum():
        raise ValueError("USGS origin reused")
    return indices,ambiguous


def origin_check(x,p,both,five,records,e):
    i = np.flatnonzero(both)
    j = p.ids[i]
    targets = np.column_stack([x.time,x.lat,x.lon,x.depth])[j]
    idx,ambiguous = match(targets,records)
    good = idx>=0
    orig = targets.copy()
    orig[good] = records[idx[good],:4]
    old = m.windows.masks(e)["small"][i]
    case = five[i]
    late = p.g[2,i]&~p.hit[i,0]

    def score(v):
        keep = np.zeros_like(both)
        keep[i] = good&~v
        z = m.c.contrasts(m.c.means(p,keep))[0]
        return dict(pa=float(z[0]),cosine=float(z[1]))

    def screen(t):
        flags = m.windows.masks(m.windows.edges(records,t))["small"]
        selected = flags&late&good
        return dict(flagged=int((flags&good).sum()),retained=int((case&selected).sum()),
                    gained=int((selected&~case).sum()),all_removed=score(flags),
                    opposing_removed=score(flags&late))

    merged = {key:screen(np.column_stack([orig[:,0] if use_time else targets[:,0],
                                          orig[:,1:3] if use_site else targets[:,1:3],
                                          orig[:,3] if use_depth else targets[:,3]]))
              for key,use_time,use_site,use_depth in
              (("centroid",0,0,0),("time",1,0,0),("horizontal",0,1,0),("depth",0,0,1),("origin",1,1,1))}
    changes = []
    for k in np.flatnonzero(case&good):
        source, = e.source[(e.week==0)&(e.row==i[k])&(e.m<4.75)]
        t = records[source]
        a,b,c = m.cov.frame(*np.stack([t[1:3],targets[k,1:3],orig[k,1:3]]).T)[:,0]
        changes.append(dict(date=str(np.datetime64(int(targets[k,0]),"D")),km=distance(a,b),
                            origin_km=distance(a,c),origin_z_gap=abs(t[3]-orig[k,3]),
                            target_km=distance(b,c),target_z_change=orig[k,3]-targets[k,3],
                            lag_hours=24.*(orig[k,0]-t[0])))
    return dict(matched=int(good.sum()),ambiguous=ambiguous,flagged_matched=int((old&good).sum()),
                matched_five=int((case&good).sum()),base=score(np.zeros_like(good)),
                screens=merged,original_links=changes)


def influence(p,both,five):
    out = {}
    for name,g in (("south",both&(p.cell==8)),("north",both&(p.cell==10)),("both",both)):
        endpoints = g&~p.g[1]
        ids = np.flatnonzero(endpoints)
        trials = np.tile(g,(len(ids),1))
        trials[np.arange(len(ids)),ids] = False
        z = m.c.contrasts(m.c.means(p,trials))[:,1]
        keep = np.stack([g,g&~five,g&(p.year!=2016)])
        raw = m.c.contrasts(m.c.means(p,keep))[:,1]
        early = p.g[0,ids]&~p.hit[ids,0]
        out[name] = dict(contrast=raw[0],without_five=raw[1],without_2016=raw[2],
                         omit_one=[float(np.nanmin(z)),float(np.nanmax(z))],
                         omit_early_opposing=[float(np.nanmin(z[early])),float(np.nanmax(z[early]))])
    return out


def physics(x,p,both,five,z,v,project):
    inner = {}
    for fraction in (0.,.5,.9,1.,1.1,1.5):
        coef = z["base"]+(fraction-1.)*z["near"]
        out = project(x,p,both,five,coef)
        inner[str(fraction)] = dict(five=out["five_cosine"],changed=out["changed_half"],
                                    both=out["reassigned"]["both"],north=out["reassigned"]["north"],
                                    south=out["reassigned"]["south"])
    strong = (abs(z["base"][:,0])>=100.)&(abs(z["base"][:,1])>=50.)
    use = both.copy()
    use[both] = strong
    screens = {}
    for key,a in (("base",z["base"]),("local_both",z["local_both"]),("slab",v["slab"]),
                  ("wide",v["wide"]),("fine",v["fine"]),("dynamic",v["dynamic"])):
        row = project(x,p,use,five&use,a[strong])
        delta = abs(np.angle(a/z["base"],deg=True))
        worst = np.argmax(delta[:,0])
        screens[key] = dict(both=row["reassigned"]["both"],changed=row["changed_half"],
                            max_deg=delta[strong].max(axis=0).tolist(),
                            weakest_check_pa=abs(z["base"][worst,0]))
    # Locate unstable phases and check the very small northern baseline.
    # The same amplitude limits must hold at both ends of this comparison.
    adequate = strong&(abs(v["slab"][:,0])>=100.)&(abs(v["slab"][:,1])>=50.)
    stable = both.copy()
    stable[both] = adequate
    common = {k:project(x,p,stable,five&stable,a[adequate])["reassigned"]
              for k,a in (("base",z["base"]),("slab",v["slab"]))}
    delta = np.angle(v["slab"][:,0]/z["base"][:,0],deg=True)
    inspect = []
    for k,i in enumerate(np.flatnonzero(both)):
        early = bool(p.g[0,i] and p.cell[i]==10 and not p.hit[i,0])
        if early or abs(delta[k])>10. or not adequate[k]:
            t = x.time[p.ids[i]]
            inspect.append(dict(date=str(np.datetime64(int(t),"D")),north=bool(p.cell[i]==10),
                                early_opposing_north=early,cosine=p.u[i,0].real,
                                base_pa=abs(z["base"][k]).tolist(),slab_pa=abs(v["slab"][k]).tolist(),
                                shift_deg=delta[k],adequate=bool(adequate[k])))
    return dict(scale=inner,strong=dict(n=int(use.sum()),cases=int((five&use).sum()),models=screens),
                common=dict(n=int(stable.sum()),cases=int((five&stable).sum()),models=common),
                checks=inspect)
