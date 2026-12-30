"""Counterfactual receivers on the same ocean load and centroid clocks."""
from copy import copy

import numpy as np

if __package__:
    from . import loading_clusters as c, loading_seven_match as match
else:
    import loading_clusters as c, loading_seven_match as match

m2 = c.op.m2


def resolve(clock,coeff):
    """Stress in Pa, unit phase and tidal half at the first time of each row."""
    raw = clock*coeff[:,None,:]
    m = raw[:,:,0]
    u = m2.unit(m[:,0])
    y = m[:,0].real-m.real.mean(axis=1)
    hit = c.op.beats.interference(m[:,0],raw[:,0,1])[0].real>=0.
    return y,u,hit


def compare(p,case,y,u,hit):
    """Apply a new projection to everyone, retaining original case identities."""
    q = copy(p)
    q.y,q.u = y[:,None],u[:,None]
    def contrast(h):
        q.hit = h[:,None]
        full,rest = c.contrasts(c.means(q,np.stack([np.ones(len(case),bool),~case])))
        return dict(all=match.terms(full),without_seven=match.terms(rest),
                    decrease=match.terms(full-rest))
    return dict(changed_half=int((p.hit[:,0]!=hit).sum()),still_opposing=int((case&~hit).sum()),
                negative=int((case&(u.real<0.)).sum()),mean_cos=u[case].real.mean(),
                reassigned=contrast(hit),fixed=contrast(p.hit[:,0]))


def swaps(rows,p,i,donors,clock,change_time):
    """Substitute either a mechanism or a UTC time, holding the other fixed."""
    lookup = {v["index"]:v["mean"] for v in rows[i]["tides"]["swaps"]}
    ids = np.flatnonzero(donors&(p.cell==p.cell[i]))
    if i in ids or not len(ids):
        raise ValueError("expected other same-cell mechanisms")
    if change_time:
        # The clock is global. Local ocean propagation and fault projection
        # remain in the original target coefficients. Center within donor year.
        coefs = m2.complex_pair([rows[i]["tides"]["mean"]])
        y,u,hit = resolve(clock[ids],coefs)
    else:
        coefs = m2.complex_pair([lookup[rows[j]["index"]] for j in ids])
        y,u,hit = resolve(clock[i],coefs)
    return dict(n=len(ids),negative=int((u.real<0.).sum()),opposing=int((~hit).sum()),
                negative_opposing=int(((u.real<0.)&~hit).sum()),cosine=u.real.mean(),pa=y.mean(),
                cosine_opposing=u[~hit].real.mean() if (~hit).any() else None)


def evaluate(x,p,case,rows):
    clock = x.phase[p.ids,:,:2]
    tides = [r["tides"] for r in rows]
    mean = m2.complex_pair([v["mean"] for v in tides])
    host = m2.complex_pair([v["host"] for v in tides])
    planes = m2.complex_pair([v["planes"] for v in tides])
    if not (np.allclose(mean,x.cfs[p.ids,:2],rtol=0.,atol=1.e-6)
            and np.allclose(mean,planes.mean(axis=1),rtol=0.,atol=1.e-8)):
        raise ValueError("counterfactual reference changed")
    y,u,hit = resolve(clock,mean)
    if not (np.array_equal(hit,p.hit[:,0]) and np.allclose(y,p.y[:,0],rtol=0.,atol=1.e-6)
            and np.allclose(u,p.u[:,0],rtol=0.,atol=1.e-8)):
        raise ValueError("original opposition, phase or stress changed")
    ids = np.flatnonzero(case)
    details = {i:{} for i in ids}
    report = {}
    for key,z in (("shallow_plane",planes[:,0]),("steep_plane",planes[:,1]),("host",host)):
        y,u,hit = resolve(clock,z)
        report[key] = compare(p,case,y,u,hit)
        for i in ids:
            details[i][key] = dict(cosine=u[i].real,pa=y[i],opposition=bool(~hit[i]))
    late = p.g[-1]&~case
    opposing = late&~p.hit[:,0]
    for key,donors,time in (("late",late,False),("late_opposing",opposing,False),
                            ("time",late,True),("time_opposing",opposing,True)):
        alternatives = []
        for i in ids:
            result = swaps(rows,p,i,donors,clock,time)
            details[i][key] = result
            alternatives.append(result)
        # Each target has equal weight regardless of the number of alternatives.
        report[key] = dict(pairs=sum(a["n"] for a in alternatives),
                           negative_opposing=sum(a["negative_opposing"] for a in alternatives),
                           still_opposing=sum(a["opposing"] for a in alternatives),
                           mean_cos=np.mean([a["cosine"] for a in alternatives]),
                           mean_pa=np.mean([a["pa"] for a in alternatives]),
                           expected_negative=sum(a["negative"]/a["n"] for a in alternatives),
                           expected_opposing=sum(a["opposing"]/a["n"] for a in alternatives),
                           expected_negative_opposing=sum(a["negative_opposing"]/a["n"] for a in alternatives))
    return report,details
