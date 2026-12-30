"""Reporting and time-of-day checks at 2 and 6 north, 127 east."""
from datetime import date, datetime
import json

import numpy as np

if __package__:
    from . import loading_m4 as m, loading_transfer as tr
else:
    import loading_m4 as m, loading_transfer as tr

SITES = ((2,127),(6,127))
YEARS = m.cov.YEARS
PERIODS = (*m.quality.ERAS,(2014,2015),(2016,2016),(2017,2018))
FIELDS = ("magNst","gap","horizontalError","depthError")


def solar_hours(days,lon):
    """Mean local solar time in hours, not the civil time zone."""
    return (24.*(days%1.)+lon/15.)%24.


def key(time,lat,lon,depth,mag):
    return round(time*86400000),lat,lon,depth,mag


def metadata():
    """Include the adjoining cells because neighbor links cross boundaries."""
    search = {(y+i,x+j) for y,x in SITES for i in (-1,0,1) for j in (-1,0,1)}
    wanted = m.quality.panel(search)
    raw = m.quality.archive(search)
    m.quality.verify(wanted,raw)
    out = {}
    for uid,(t,lat,lon,depth,mag,_) in wanted.items():
        k = key(datetime.fromisoformat(t[:-1]+"+00:00").timestamp()/86400.,lat,lon,depth,mag)
        if k in out:
            raise ValueError("ambiguous archived ComCat match")
        out[k] = raw[uid]
    return out


def ndk_fields(info,centroid):
    """Station counts in CMT inversion by wave type and quoted timing error."""
    if info[17:19]!=b"B:" or info[32:34]!=b"S:" or not centroid.startswith(b"CENTROID:"):
        raise ValueError("unexpected NDK record")
    return int(info[19:22]),int(info[34:37]),float(centroid[18:22])


def station_use(x,p,local):
    """Match the two verified NDK archives to local targets only."""
    first = json.loads((tr.ROOT/"data/sources.json").read_text())["gcmt"]["files"]
    later = json.loads((tr.STUDY/"gcmt.json").read_text())["outputs"]
    def join(t,y,u,z):
        return round(t*86400.,1),y,u,z
    keys = {join(x.time[i],x.lat[i],x.lon[i],x.depth[i]):j
            for j,i in enumerate(p.ids) if local[j]}
    out = np.full((len(p.ids),3),np.nan)
    for path,record in ((tr.ROOT/".cache/sources/gcmt/jan76_dec20.ndk",first),
                        (tr.ROOT/".cache/loading/later.ndk",later)):
        tr.weather.check_file(path,record[path.name])
        rows = path.read_bytes().splitlines()
        for ref,info,cen in zip(rows[::5],rows[1::5],rows[2::5],strict=True):
            if not b"1990"<=ref[5:9]<=b"2025":
                continue
            lon = float(cen[34:42])
            if not 126.5<=lon<127.5:
                continue
            day = (date.fromisoformat(ref[5:15].decode().replace("/","-"))-tr.EPOCH).days
            h,minute,sec = map(float,ref[16:26].split(b":"))
            t = day+(3600*h+60*minute+sec+float(cen[10:18]))/86400.
            j = keys.get(join(t,float(cen[22:29]),lon,float(cen[48:53])))
            if j is not None:
                if np.isfinite(out[j]).any():
                    raise ValueError("duplicate target in NDK")
                out[j] = ndk_fields(info,cen)
    if not np.isfinite(out[local]).all():
        raise ValueError("missing NDK metadata")
    return out


def catalog_summary(rows):
    magnitudes = [float(r["mag"]) for r in rows]
    mc = m.cov.obs.completeness(magnitudes)
    def summary(group):
        subset = m.quality.summarize(group)
        return {k:subset[k] for k in ("n",*FIELDS)}
    small = [r for r in rows if float(r["mag"])<4.75]
    mb45 = [r for r in small if float(r["mag"])==4.5 and r["magType"]=="mb"]
    bins = np.zeros(4,int)
    for r in small:
        t = datetime.fromisoformat(r["time"][:-1]+"+00:00").timestamp()/86400.
        bins[int(solar_hours(t,float(r["longitude"]))//6)] += 1
    return dict(small=summary(small),mb45=summary(mb45),solar_6h=bins.tolist(),
                large=len(rows)-len(small),mc=mc[0] if mc else None)


def reporting(p,site,raw,stations):
    reach = m.cov.stations(np.asarray(SITES))
    result = []
    for col,center in enumerate(SITES):
        events = [r for r in raw.values() if m.quality.selected(float(r["latitude"]),
                  float(r["longitude"]),float(r["depth"]),{center})]
        years = []
        for year,d in zip(YEARS,reach[:,col],strict=True):
            rows = [r for r in events if int(r["time"][:4])==year]
            v = catalog_summary(rows)
            years.append(dict(year=int(year),fourth_km=float(d),large=v["large"],
                              small=v["small"]["n"],magNst=v["small"]["magNst"]))
        periods = []
        for first,last in PERIODS:
            v = catalog_summary([r for r in events if first<=int(r["time"][:4])<=last])
            t = (site==col)&(p.year>=first)&(p.year<=last)
            summary = np.median(stations[t],axis=0).tolist() if t.any() else None
            v.update(start=first,end=last,targets=int(t.sum()),ndk_medians=summary,
                     fourth_km=float(np.median(reach[(YEARS>=first)&(YEARS<=last),col])))
            periods.append(v)
        result.append(dict(center=list(center),years=years,periods=periods))
    return result


def clock_trials(lunar,solar):
    """Same solar time each day of the month, conditioned on M2/S2 half."""
    half = (lunar*solar.conjugate()).real>=0.
    return m.c.op.m2.unit(lunar[half==half[0]]).real


def clock_check(x,p,local,five):
    src = json.loads(m.c.op.SOURCE.read_text())["targets"]
    lookup = {r["time"]:r for r in src}
    expected = np.zeros(len(local))
    selected = []
    trials = []
    for i in np.flatnonzero(local):
        j = p.ids[i]
        r = lookup[x.time[j]]
        lunar = m.c.op.m2.complex_pair(r["month"])*x.cfs[j,0]
        values = clock_trials(lunar,x.raw[j,0,1])
        if not np.isclose(values[0],p.u[i,0].real,atol=1.e-9,rtol=0):
            raise ValueError("original clock changed")
        expected[i] = values.mean()
        if five[i]:
            selected.append(dict(date=str(np.datetime64(int(x.time[j]),"D")),days=len(values),
                                 negative=int((values<0.).sum()),observed=values[0],expected=expected[i]))
            trials.append(values)
    # Enumerate the full Cartesian product of days for these five pairs.
    # Independent shifts keep centroid/neighbor solar hours and lag fixed.
    # We move the clock only, never recompute real neighbor availability.
    sums = np.zeros(1)
    for v in trials:
        sums = (sums[:,None]+v).ravel()
    scores = sums/len(trials)
    actual = p.u[five,0].real.mean()
    def contrast(mask):
        table = m.c.means(p,mask)
        base = m.c.contrasts(table)[0,1]
        w = m.c.balance(p,mask)[0]
        vals = np.empty((3,2))
        for j,g in enumerate(p.g):
            for k,h in enumerate((p.hit[:,0],~p.hit[:,0])):
                vals[j,k] = np.average(expected[g&h],weights=w[g&h])
        clock = m.c.op.contrast(vals)
        return dict(observed=base,clock=clock,residual=base-clock)
    return dict(cases=selected,days=len(scores),observed=actual,expected=scores.mean(),
                at_most=int((scores<=actual+1.e-10).sum()),
                central_95=np.percentile(scores,[2.5,97.5]).tolist(),
                both=contrast(local),without_five=contrast(local&~five))


def screens(p,local,five,meta):
    def keep(k,criterion):
        return np.array([i in meta and meta[i][k] is not None and criterion(meta[i][k])
                         for i in range(len(local))])
    variants = {"all":five,"mag_stations10":keep("magNst",lambda v:v>=10),
                "mag_stations20":keep("magNst",lambda v:v>=20),
                "depth10":keep("depthError",lambda v:v<=10.),
                "horizontal10":keep("horizontalError",lambda v:v<=10.),
                "gap180":keep("gap",lambda v:v<=180.)}
    variants["quality"] = variants["mag_stations10"]&variants["depth10"]&variants["horizontal10"]&variants["gap180"]
    for j in (41,42,44,45,46,47):
        variants["floor"+str(j)] = keep("mag",lambda v:v>=j/10.)
    out = {}
    for region,mask in (("both",local),("eleven",np.ones_like(local))):
        base = m.c.contrasts(m.c.means(p,mask))[0]
        summary = dict(pa=base[0],cosine=base[1],screens={})
        for name,criterion in variants.items():
            drop = five&criterion
            after = m.c.contrasts(m.c.means(p,mask&~drop))[0]
            summary["screens"][name] = dict(n=int(drop.sum()),pa=after[0],cosine=after[1],
                 phase_decrease=base[1]-after[1],pa_decrease=base[0]-after[0])
        out[region] = summary
    return out


def receiver_support(x,p,site,stations,five):
    """Compare body-wave station support in GCMT across the two endpoint periods."""
    mws = x.mw[p.ids]
    body = stations[:,0]
    result = {}
    for j,name in enumerate(("south","north")):
        area = site==j
        first,last = (body[area&g] for g in (p.g[0],p.g[2]))
        lower = max(first.min(),last.min())
        upper = min(first.max(),last.max())
        def summarize(mask):
            kept = area&mask
            table = m.c.means(p,kept)
            score = m.c.contrasts(table)[0,1]
            counts = [[int((kept&g&h).sum()) for h in (p.hit[:,0],~p.hit[:,0])]
                      for g in (p.g[0],p.g[2])]
            return dict(counts=counts,five=int((kept&five).sum()),
                        contrast=float(score) if np.isfinite(score) else None)
        result[name] = dict(early=[first.min(),first.max()],late=[last.min(),last.max()],
                            overlap=summarize((body>=lower)&(body<=upper)),
                            mw52=summarize(mws>=5.2),mw55=summarize(mws>=5.5))
    return result


def compare(x,p,records,e):
    site = m.cov.assigned(*x.center[p.cell].T,np.array(SITES))
    local = site>=0
    small = m.windows.masks(e)["small"]
    five = local&small&p.g[-1]&~p.hit[:,0]
    if local.sum()!=80 or (local&small).sum()!=8 or five.sum()!=5:
        raise ValueError("wrong comparison sample")
    stations = station_use(x,p,local)
    raw = metadata()
    meta = {}
    links = local[e.row]&(e.week==0)&(e.m>=4.)&(e.m<4.75)
    for k in np.flatnonzero(links):
        i = e.row[k]
        if i in meta:
            raise ValueError("expected single small neighbor")
        j = p.ids[i]
        t,lat,lon,depth,mag = records[e.source[k]]
        row = raw[key(t,lat,lon,depth,mag)]
        fields = {f:float(row[f]) if row[f] else None for f in FIELDS}
        meta[i] = dict(date=str(np.datetime64(int(x.time[j]),"D")),center=SITES[site[i]][0],
                       opposing=bool(~p.hit[i,0]),mag=mag,mag_type=row["magType"],**fields,
                       within_cell=m.quality.selected(lat,lon,depth,{SITES[site[i]]}),
                       neighbor_solar_hour=solar_hours(t,lon),target_solar_hour=solar_hours(x.time[j],x.lon[j]),
                       target_body_stations=stations[i,0],target_surface_stations=stations[i,1],
                       target_seconds=stations[i,2])
    if set(meta)!=set(np.flatnonzero(local&small)):
        raise ValueError("neighbor join incomplete")
    return dict(stations_sha256=m.c.state.sha(m.cov.STATIONS),neighbors=list(meta.values()),
                receiver_support=receiver_support(x,p,site,stations,five),
                reporting=reporting(p,site,raw,stations),clock=clock_check(x,p,local,five),
                deletion=screens(p,local,five,meta))
