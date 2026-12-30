"""Finite-element strains under matched fields with optional complex mantle shear."""
import sys
from itertools import product
from types import SimpleNamespace
from concurrent.futures import ProcessPoolExecutor

import numpy as np
from scipy.sparse import tril
from shared import (CACHE, RAW, HERE, HOURS, NAMES, OMEGA, as_complex,
                    check_inputs, dump, read, sha)
import spatial as sea
from scripts import loading_east_fem as fem

sys.path.insert(0, str(CACHE/"packages"))
from cvxopt import matrix, spmatrix, cholmod


def factor(k):
    """A common positive definite factor for all static loads and dynamic iterations."""
    a = tril(k,format="coo")
    h = spmatrix(a.data, a.row, a.col, size=a.shape)
    f = cholmod.symbolic(h)
    cholmod.numeric(h,f)
    def apply(force):
        rhs = matrix(np.asfortranarray(np.column_stack([force.real,force.imag])))
        cholmod.solve(f,rhs)
        u,v = np.hsplit(np.asarray(rhs),2)
        return u + 1j*v
    return apply


def maxwell(mu, omega, eta):
    """Complex shear modulus in GPa. Keep the bulk modulus elastic."""
    q = omega*eta/(mu*1.e9)
    return mu*(1j*q)/(1+1j*q)


def rheology(axes, lame, shear, rho, w, eta, k, free):
    """Static elasticity plus real and imaginary increments, in a fixed deep region."""
    if eta is None:
        return lame,shear,None
    lower = fem.centers(axes)[2]>=45.
    delta = np.where(lower,maxwell(shear,w,eta)-shear,0j)
    def increment(change):
        full = fem.stiffness(axes,lame-2*change/3,shear+change,rho)[0]
        return full[free,:][:,free]-k
    dk = increment(delta.real)+1j*increment(delta.imag)
    return lame-2*delta/3,shear+delta,dk


def solve_dynamic(stiffness,inverse,delta,mass,w,f):
    """Precondition by the shared elastic factor. Stop on the full complex residual."""
    u = inverse(f)
    for it in range(1,10):
        diff = (delta @ u if delta is not None else 0)-mass[:,None]*w**2*u
        r = f-(stiffness @ u+diff)
        norm = np.linalg.norm(r)/np.linalg.norm(f)
        if norm<1.e-10:
            return u,dict(iterations=it,relative_residual=norm)
        u += inverse(r)
    raise ValueError(f"viscoelastic residual {norm}")


def interpolation(axes, locations):
    """Trilinear weights and derivative coefficients only at the required elements."""
    centers = fem.centers(axes)
    ijk = np.stack([np.interp(q,c,np.arange(len(c)),left=np.nan,right=np.nan)
                    for q,c in zip(locations.reshape(-1,3).T,centers,strict=True)],axis=1)
    if not np.isfinite(ijk).all():
        raise ValueError("receiver outside mesh")
    ind = ijk[:,None,:].astype(int)+fem.CORNERS
    flat = np.ravel_multi_index(ind.transpose(2,0,1),tuple(map(len,centers)))
    elem,local = np.unique(flat,return_inverse=True)
    weight = np.prod(1-abs(ijk[:,None,:]-ind),axis=2)
    length = np.stack([a.ravel() for a in np.meshgrid(*map(np.diff,axes),indexing="ij")],axis=1)
    grad = fem.SIGN/(4*length[elem,None,:])
    nodes = fem.corners(axes)[elem]
    return SimpleNamespace(grad=grad,weight=weight,nodes=nodes,elem=elem,local=local.reshape(flat.shape),
                           shape=locations.shape[:-1])


def stresses(ip,u,lame,shear):
    """East, south, down. Recover full complex Cauchy tensor in Pa."""
    nodal = u.reshape(3,-1,u.shape[1])[:,ip.nodes,:]
    grad = np.einsum("icaw,caj->cijw",nodal,ip.grad)
    trace = np.trace(grad,axis1=1,axis2=2)
    tensor = shear.ravel()[ip.elem,None,None,None]*(grad+grad.swapaxes(1,2))
    for i in range(3):
        tensor[:,i,i] += lame.ravel()[ip.elem,None]*trace
    out = np.einsum("pc,pcijw->pijw",ip.weight,tensor[ip.local])
    return out.reshape(*ip.shape,3,3,u.shape[1])


def panel():
    rows = read(RAW/"east.json")["targets"]
    panel = {r["time"]:r for r in read(RAW/"downdip.json")["targets"]}
    targets = [panel[r["time"]] for r in rows]
    for r,t in zip(rows,targets,strict=True):
        if any(abs(r[k]-t[k])>1e-9 for k in ("lat","lon","depth","mw")):
            raise ValueError("geometry changed")
    return targets


def job(task):
    center,case = task
    rows = panel()
    lat,lon,depth = np.array([[r[k] for k in ("lat","lon","depth")] for r in rows]).T
    pick = np.floor(lat+.5)==center
    grids = fem.read_grids()
    axes = fem.mesh(fine=case=="fine")
    pos = fem.xyz(lat[pick],lon[pick],depth[pick],center,grids)
    xyz = pos[None,...]+np.array([-10,0,10])[:,None,None]*np.array([0.,0.,1.])
    ip = interpolation(axes,xyz)
    gauge = (1.43896,125.19045) if center==2 else (7.1537,125.66286)
    loads,ocean = sea.fields(grids,center,axes,gauge,small=case!="slab")
    main = sea.MAIN+"_field_100"
    if case!="slab":
        loads = {k:loads[k] for k in ("atlas",main,sea.MAIN+"_disk_100")}
    lame,shear,rho = fem.material(axes,center,grids,"slab")
    if case in ("crust","double"):
        l,m,_ = fem.material(axes,center,grids,"crust")
        factor_slab = 2 if case=="double" else 0
        lame,shear = l+factor_slab*(lame-l),m+factor_slab*(shear-m)
    full,mass,free = fem.stiffness(axes,lame,shear,rho)
    k = full[free,:][:,free]
    apply = factor(k)
    diagnostics = dict(dof=int(free.sum()),max_relative_residual=0.)
    results = {}
    print(task,len(loads),"fields, factored",flush=True)
    keys = list(loads)
    for first in range(0,len(keys),6):
        group = keys[first:first+6]
        f = np.column_stack([loads[name] for name in group])
        u = np.zeros_like(f)
        u[free] = apply(f[free])
        rel = np.linalg.norm(k@u[free]-f[free],axis=0)/np.linalg.norm(f[free],axis=0)
        diagnostics["max_relative_residual"] = max(diagnostics["max_relative_residual"],max(rel))
        if max(rel)>1e-9:
            raise ValueError("static residual")
        for key,value in zip(group,np.split(stresses(ip,u,lame,shear),len(group),axis=-1),strict=True):
            results[key] = value
    if case=="slab":
        for tag,eta in (("inertia",None),("maxwell_fast",5e17),("maxwell_slow",1e19)):
            out,diag = [],[]
            for i,w in enumerate(OMEGA):
                l,m,delta = rheology(axes,lame,shear,rho,w,eta,k,free)
                f = loads[main][:,i:i+1]
                u = np.zeros_like(f)
                u[free],test = solve_dynamic(k,apply,delta,mass[free],w,f[free])
                out.append(stresses(ip,u,l,m))
                diag.append(test)
            results[tag] = np.concatenate(out,axis=-1)
            diagnostics[tag] = diag
    stem = f"vol-{center}-{case}"
    np.savez_compressed(CACHE/(stem+".npz"),**results)
    dump(CACHE/(stem+".json"),dict(diagnostics=diagnostics,ocean=ocean,
                                  solver=sha(HERE/"volume.py"),water=sha(HERE/"spatial.py")))
    print(task,diagnostics,flush=True)


def generate():
    check_inputs()
    with ProcessPoolExecutor(max_workers=4) as pool:
        list(pool.map(job,product([2,6],["slab","fine","crust","double"])))


if __name__=="__main__":
    generate()
