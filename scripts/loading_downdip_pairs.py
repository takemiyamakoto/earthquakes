"""One-to-one comparisons of earthquakes with and without a small neighbor."""
import numpy as np

if __package__:
    from .loading_magnitude_pairs import frame
else:
    from loading_magnitude_pairs import frame

KM, DZ, YEARS, MW, KPA = 100., 25., 3, .5, 10.


def assign(cost):
    """Maximum cardinality then minimum total cost on finite nonnegative edges.

    Rectangular Hungarian algorithm. A dummy column per row allows any
    unmatched set. A single dummy costs more than all real edges of any
    matching together. Dropping isolated rows first keeps this cheap.
    """
    if np.isnan(cost).any() or (cost < 0).any():
        raise ValueError("invalid matching costs")
    finite = np.isfinite(cost)
    rows, cols = np.flatnonzero(finite.any(axis=1)), np.flatnonzero(finite.any(axis=0))
    if not len(rows):
        return rows, cols
    if len(rows) > len(cols):
        j, i = assign(cost.T)
        return i, j
    n, m = len(rows), len(cols)
    penalty = 1.+n*cost[finite].max()
    a = np.column_stack((cost[np.ix_(rows, cols)],np.full((n,n),penalty)))
    # Column zero anchors the alternating tree for the current row.
    owner = np.zeros(m+n+1, int)
    prev = np.zeros_like(owner)
    u, v = np.zeros(n+1), np.zeros(len(owner))
    for i in range(1,n+1):
        owner[0] = i
        seen = np.zeros(len(owner), bool)
        slack = np.full(len(owner),np.inf)
        j = 0
        while owner[j]:
            seen[j] = True
            r = owner[j]
            reduced = a[r-1]-u[r]-v[1:]
            improve = (reduced < slack[1:]) & ~seen[1:]
            slack[1:][improve] = reduced[improve]
            prev[1:][improve] = j
            j = np.argmin(np.where(seen,np.inf,slack))
            step = slack[j]
            u[owner[seen]] += step
            v[seen] -= step
            slack[~seen] -= step
        while j:
            owner[j] = owner[prev[j]]
            j = prev[j]
    real = np.flatnonzero(owner[1:m+1])
    return rows[owner[real+1]-1], cols[real]


def make_pairs(x, eligible, up, strict):
    """Assign before reading phase or Pa outcomes. Flagged targets come first."""
    pairs = []
    stress = np.arcsinh(x.stress/KPA)
    for slab in np.unique(x.slab[eligible]):
        for half in (True,False):
            ok = eligible & (x.slab==slab) & (x.opp==half)
            left, right = np.flatnonzero(ok & x.small), np.flatnonzero(ok & ~x.small)
            if not len(left) or not len(right):
                continue
            a, b = left[:,None], right[None,:]
            h = 6371.*np.arccos(np.clip(up[left] @ up[right].T,-1.,1.))
            z, year = abs(x.depth[a]-x.depth[b]), abs(x.year[a]-x.year[b])
            allow = (h<=KM)&(z<=DZ)&(year<=YEARS)
            cost = (h/KM)**2+(z/DZ)**2+(year/YEARS)**2+((x.mw[a]-x.mw[b])/MW)**2
            if strict:
                allow &= (x.fault[a]==x.fault[b]) & ((x.t[a]<x.p[a])==(x.t[b]<x.p[b]))
                cost += (stress[a]-stress[b])**2
            i,j = assign(np.where(allow,cost,np.inf))
            pairs.extend(zip(left[i],right[j],strict=True))
    i,j = np.asarray(pairs,int).reshape(-1,2).T
    if len(np.unique([i,j]))!=2*len(i):
        raise ValueError("event reused in matching")
    return i,j


def balance(x, up, i, j):
    if not len(i):
        return None
    h = 6371.*np.arccos(np.clip((up[i]*up[j]).sum(axis=1),-1.,1.))
    def distance(z):
        return float(abs(z[i]-z[j]).mean())
    return dict(horizontal_km=float(h.mean()),depth_km=distance(x.depth),
                year=distance(x.year),mw=distance(x.mw),stress_kpa=distance(x.stress),
                asinh_stress=distance(np.arcsinh(x.stress/KPA)),t_deg=distance(x.t),
                same_fault=float((x.fault[i]==x.fault[j]).mean()),
                same_alignment=float(((x.t[i]<x.p[i])==(x.t[j]<x.p[j])).mean()))


def groups(x, up, i, j, full):
    """Each pair has equal weight. Subgroups follow the flagged receiver."""
    values = {"cosine":x.cos,"pa":x.pa}
    out = {}
    for label, mask in (("all",np.ones(len(i),bool)), ("t_closer",x.t[i]<x.p[i]),
                        ("p_closer",x.t[i]>x.p[i])):
        halves = {}
        for name,half in (("opposing",True),("reinforcing",False)):
            use = mask & (x.opp[i]==half)
            a,b = i[use],j[use]
            entry = {"pairs":len(a)}
            if full:
                entry["slabs"] = len(np.unique(x.slab[a]))
                entry["balance"] = balance(x,up,a,b)
            for key,y in values.items():
                entry[key] = float((y[a]-y[b]).mean()) if len(a) else None
                if full:
                    entry[key+"_flagged"] = float(y[a].mean()) if len(a) else None
                    entry[key+"_unflagged"] = float(y[b].mean()) if len(a) else None
            halves[name] = entry
        a,b = halves["opposing"],halves["reinforcing"]
        halves["gap"] = {key:a[key]-b[key] if a["pairs"] and b["pairs"] else None for key in values}
        out[label] = halves
    return out


def compare(x, eligible):
    """Rematch omitting each year from both sides, including cross-year pairs."""
    up = frame(x.lat,x.lon)[:,0]
    if not np.isfinite(np.column_stack([v[eligible] for v in
            (x.t,x.p,x.cos,x.pa,x.stress,x.depth,x.year,x.mw,up)])).all():
        raise ValueError("incomplete matched panel")
    years = np.unique(x.year[eligible])
    out = {"flagged":int((eligible & x.small).sum()),"unflagged":int((eligible & ~x.small).sum()),
           "criteria":dict(horizontal_km=KM,depth_km=DZ,years=YEARS,mw_scale=MW,stress_kpa_scale=KPA)}
    for name,strict in (("local",False),("strict",True)):
        i,j = make_pairs(x,eligible,up,strict)
        result = groups(x,up,i,j,True)
        result.update(pairs=len(i),balance=balance(x,up,i,j))
        trials = []
        for year in years:
            a,b = make_pairs(x,eligible & (x.year!=year),up,strict)
            trial = groups(x,up,a,b,False)
            if year==2016:
                result["without_2016"] = trial
            trials.append(trial)
        for label in ("all","t_closer","p_closer"):
            for half,entry in result[label].items():
                for key in ("cosine","pa"):
                    data = [trial[label][half][key] for trial in trials if trial[label][half][key] is not None]
                    entry[key+"_omit_year"] = dict(valid=len(data),span=[min(data),max(data)] if data else None)
        out[name] = result
    return out
