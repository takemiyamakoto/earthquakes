"""Historical ComCat screens for earlier events around deep Global CMT centroids."""
from datetime import datetime
import hashlib
from pathlib import Path

import numpy as np

if __package__:
    from . import loading_opposition as op, loading_magnitude_mix as mix
    from .loading_magnitude_pairs import frame
else:
    import loading_opposition as op, loading_magnitude_mix as mix
    from loading_magnitude_pairs import frame

ROOT = Path(__file__).resolve().parents[1]
# Hash each table through December 2025 including its header. The smaller
# table was derived for the first-week study and ends later than this panel.
INPUTS = {
    "data/history.csv": (70403, "54f0d78537ee1a710958dd7460f3205c55814aa0e67c229c61be1ed7b59841f7"),
    "data/catalog.csv": (33889, "d0288aeebd6acea54fd5499dd3ea47c93b40df7f052bb05592173e69679df029"),
    ".cache/soon/small.csv": (330956, "65535d0cb075eba1cda8671ca3d1ed00885e96a9ab85d6c7e68c16ee78b8f2ef"),
}
START = int(np.datetime64("1990-01-01").astype(int))
END = int(np.datetime64("2026-01-01").astype(int))
WINDOW = 7.
# Thresholds on reported magnitude, horizontal km and absolute depth gap in km.
# The cached tables omit 4.75 <= M < 4.8. Their magnitudes use mixed scales.
SCREENS = {"close4": (4.,50.,25.), "close48": (4.8,50.,25.), "wide5": (5.,200.,None)}


def catalog():
    """Read only the numeric prefix. A trailing place name can contain commas."""
    out = np.empty((sum(n for n,_ in INPUTS.values()),5))
    seen = set()
    offset = 0
    for name,(n,expected) in INPUTS.items():
        with (ROOT/name).open("rb") as f:
            digest = hashlib.sha256(next(f))
            for i in range(offset,offset+n):
                row = next(f)
                digest.update(row)
                uid,t,lat,lon,z,m = row.split(b",",6)[:6]
                if uid in seen or not b"1990"<=t<b"2026" or not t.endswith(b"Z"):
                    raise ValueError("duplicate id or unexpected UTC interval")
                seen.add(uid)
                day = datetime.fromisoformat(t[:-1].decode()+"+00:00").timestamp()/86400.
                out[i] = day,float(lat),float(lon),float(z),float(m)
            if digest.hexdigest()!=expected:
                raise ValueError("ComCat prefix changed in "+name)
        offset += n
    return out[out[:,0].argsort()]


def flags(records, targets, minutes):
    """Any qualifying event between seven days and the self-match margin."""
    if minutes<=0 or minutes>=WINDOW*1440 or np.any(np.diff(records[:,0])<0):
        raise ValueError("invalid origin time exclusion or nonchronological input")
    out = {key:np.zeros(len(targets),bool) for key in SCREENS}
    origins = records[:,0]
    # Exclude the precise upper boundary as well as all later events.
    start = np.searchsorted(origins,targets[:,0]-WINDOW)
    end = np.searchsorted(origins,targets[:,0]-minutes/1440.)
    centers = frame(targets[:,1],targets[:,2])[:,0]
    for i,(a,b) in enumerate(zip(start,end,strict=True)):
        _,lat,lon,z,m = records[a:b].T
        distance = 6371.*np.arccos(np.clip(frame(lat,lon)[:,0] @ centers[i],-1.,1.))
        for key,(threshold,km,dz) in SCREENS.items():
            hit = (m>=threshold)&(distance<=km)
            if dz is not None:
                hit &= abs(z-targets[i,3])<=dz
            out[key][i] = hit.any()
    return out


def summaries(p, draw):
    """Keep the same year draws across screens and rebuild the cell weights."""
    w = mix.resampled_weights(p,draw)
    means = np.empty((len(draw),2,2,2))
    for j,g in enumerate(p.g[[0,-1]]):
        for k,h in enumerate((p.hit[:,0],~p.hit[:,0])):
            wt = np.where(g&h,w,0.)
            y = np.column_stack([p.y[:,0],p.u[:,0].real])
            means[:,j,k] = op.ratio(wt @ y,wt.sum(axis=1,keepdims=True))
    return op.contrast(means.transpose(0,3,1,2))


def compare(x,p):
    ids = p.ids
    t = x.time[ids]
    eligible = (t>=START+WINDOW)&(t<END)
    if not np.all(x.deep[ids]&x.quiet[ids]&(x.mw[ids]>=5.)):
        raise ValueError("expected quiet deep panel")
    targets = np.column_stack([t,x.lat[ids],x.lon[ids],x.depth[ids]])[eligible]
    records = catalog()
    keep = {"baseline":eligible}
    for minutes in (10,60):
        flagged = flags(records,targets,minutes)
        for name,f in flagged.items():
            valid = eligible.copy()
            valid[eligible] = ~f
            keep[name if minutes==10 else name+"_hour"] = valid
    # The shorter first era has its own calendar. Never resample pre-1990
    # years, even as empty blocks. All thresholds use the same draws.
    from types import SimpleNamespace
    samples = mix.calendars(SimpleNamespace(g=p.g&eligible,year=p.year,ids=ids))
    trials = np.vstack([eligible,samples])
    base = summaries(p,trials)
    out = {"catalog_count":len(records),"start_utc":"1990-01-08","end_utc":"2025-12-31",
           "days":WINDOW,"margins_minutes":[10,60],"criteria":SCREENS,"screens":{}}
    for name,valid in keep.items():
        v = summaries(p,trials*valid)
        groups = op.split_weights(p.g&valid,p.hit[:,0])
        s = {"n":int(valid.sum()),"counts":groups.sum(axis=2).tolist(),
             "cells":int(len(np.unique(p.cell[valid]))),
             "paired_cells":int(np.stack([(groups[[0,-1]]&(p.cell==c)).any(axis=2).all()
                                            for c in np.unique(p.cell)]).sum())}
        for j,k in enumerate(("pa","projection")):
            s[k] = v[0,j]
            s[k+"_years"] = op.ranges(v[1:,j])
            s[k+"_change_years"] = op.ranges(v[1:,j]-base[1:,j])
        out["screens"][name] = s
    return out
