"""One-to-one magnitude comparisons at similar deep receivers."""
from functools import lru_cache

import numpy as np

HORIZONTAL = 50.
VERTICAL = 25.
SIMILARITY = .7


def frame(lat, lon):
    """Match tide::Site in the Rust loading calculation. Inputs are degrees."""
    phi = np.deg2rad(lat)
    phi = np.arctan2(.99330562*np.sin(phi),np.cos(phi))
    az = np.deg2rad(lon)
    s,c = np.sin(phi),np.cos(phi)
    u,v = np.sin(az),np.cos(az)
    return np.array([[c*v,c*u,s],[s*v,s*u,-c],[-u,v,np.zeros_like(u)]]).transpose(2,0,1)


def tensors(M):
    """Recover the symmetric matrix from Frobenius unit coordinates."""
    if M.ndim!=2 or M.shape[1]!=6 or not np.allclose((M*M).sum(axis=1),1.,atol=1.e-7):
        raise ValueError("unit mechanism coordinates required")
    u,s,e = M[:,:3].T
    a,b,c = M[:,3:].T/np.sqrt(2.)
    return np.array([[u,a,b],[a,s,c],[b,c,e]]).transpose(2,0,1)


def geometry(basis, depth, dc, i, j):
    """Arc distance, absolute depth gap and signed mechanism similarity."""
    a,b = basis[i],basis[j]
    u,v = a[:,0],b[:,0]
    cos = np.clip(np.sum(u*v,axis=1),-1.,1.)
    # Parallel-transport the two tangent vectors of j to i on the short
    # arc. The radial component follows local up, as in background.rs.
    tangent = b[:,1:]
    k = np.sum(tangent*u[:,None,:],axis=2)/(1.+cos[:,None])
    shifted = tangent-k[:,:,None]*(u+v)[:,None,:]
    r = np.zeros((len(i),3,3))
    r[:,0,0] = 1.
    r[:,1:,1:] = a[:,1:] @ shifted.transpose(0,2,1)
    transported = r @ dc[j] @ r.transpose(0,2,1)
    sim = (transported*dc[i]).sum(axis=(1,2))
    return np.column_stack((6371.*np.arccos(cos),abs(depth[i]-depth[j]),np.clip(sim,-1.,1.)))


def match(g, n, m):
    """Maximize pair count, then minimize summed cost. No event is reused.

    Each exact stratum is small. The bit mask tracks used events on
    the smaller side. Missing edges remain inadmissible at any cost.
    """
    h,z,s = g.T
    cost = (h/HORIZONTAL)**2+(z/VERTICAL)**2+(1.-s)/(1.-SIMILARITY)
    cost[(h>HORIZONTAL)|(z>VERTICAL)|(s<SIMILARITY)] = np.inf
    matrix = cost.reshape(n,m)
    if m>n:
        matrix = matrix.T

    @lru_cache(None)
    def best(row, used):
        if row==len(matrix):
            return 0,0.,()
        result = best(row+1,used)
        for col,value in enumerate(matrix[row]):
            if not np.isfinite(value) or used & (1<<col):
                continue
            count,total,edges = best(row+1,used | (1<<col))
            idx = row*m+col if n>=m else col*m+row
            result = min(result,(count-1,total+value,(idx,)+edges))
        return result

    return np.array(best(0,0)[2],dtype=int)


def balance(g):
    if not len(g):
        return None
    h,z,s = g.mean(axis=0)
    return dict(horizontal_km=float(h),depth_gap_km=float(z),similarity=float(s))


def compare(x,p,M):
    """Three eras by [reinforcing, opposing], smaller minus larger.

    Differences weight pairs equally. Exact strata include the observed
    half, so this diagnostic compares recorded times only. The supported
    cells can differ by era and half.
    """
    ids = p.ids
    if len(ids)!=len(M) or np.any(x.mw[ids]<5.) or not np.all(x.deep[ids]):
        raise ValueError("expected deep Mw 5+ panel and aligned orientations")
    basis = frame(x.lat[ids],x.lon[ids])
    dc = tensors(M)
    depth = x.depth[ids]
    small = x.mw[ids]<5.5
    half = ~p.hit[:,0]
    matches = np.zeros((3,2,len(p.weight)),dtype=int)
    full,kept = [],[]
    # Build all candidate edges before accessing either response.
    for era,h,cell in np.ndindex(matches.shape):
        mask = (p.era==era)&(half==h)&(p.cell==cell)
        lo,hi = np.flatnonzero(mask&small),np.flatnonzero(mask&~small)
        if not len(lo) or not len(hi):
            continue
        i,j = np.repeat(lo,len(hi)),np.tile(hi,len(lo))
        g = geometry(basis,depth,dc,i,j)
        take = match(g,len(lo),len(hi))
        full.extend(g)
        kept.extend(zip(i[take],j[take],strict=True))
        matches[era,h,cell] = len(take)

    i,j = np.asarray(kept,dtype=int).reshape(-1,2).T
    if len(np.unique([i,j]))!=2*len(i):
        raise ValueError("event reused")
    occupied = matches>0
    normal = (.6*x.unclamp[ids,0,None]*x.phase[ids,:,0]).real
    values = {"normal_pa":normal[:,0]-normal.mean(axis=1),"phase_projection":p.u[:,0].real}
    out = {"criteria":{"horizontal_km":HORIZONTAL,"depth_gap_km":VERTICAL,"similarity":SIMILARITY},
           "small":int(small.sum()),"large":int((~small).sum()),
           "candidate_edges":len(full),"pairs":len(i),"counts":matches.sum(axis=2).tolist(),
           "cells":occupied.sum(axis=2).tolist(),"pairs_by_cell":matches.sum(axis=(0,1)).tolist(),
           "common_endpoint_cells":int(occupied[[0,2]].all(axis=(0,1)).sum()),
           "before":balance(np.asarray(full)),"after":balance(geometry(basis,depth,dc,i,j))}
    for name,v in values.items():
        delta = v[i]-v[j]
        table = []
        for era in range(3):
            row = []
            for h in range(2):
                use = (p.era[i]==era)&(half[i]==h)
                row.append(float(delta[use].mean()) if use.any() else None)
            table.append(row)
        out[name] = {"small_minus_large":table}
        if occupied[[0,2]].any(axis=2).all():
            first,last = table[0],table[-1]
            out[name]["extra_decline_difference"] = (last[0]-first[0])-(last[1]-first[1])
    return out
