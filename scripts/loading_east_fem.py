"""A local 3-D elastic comparison for the two 127 E cells.

Coordinates east, south, down in km. Moduli in GPa and density in g/cm^3
give wave speeds in km/s. Tractions use Pa, so nodal displacements are
scaled by 1e9 and recovered stresses are in Pa. Fourier convention +iwt.
"""
from itertools import product
import json
from types import SimpleNamespace

import numpy as np
from scipy import sparse
from scipy.interpolate import RegularGridInterpolator
from scipy.ndimage import map_coordinates

if __package__:
    from . import loading_weather as weather, loading_state as state
else:
    import loading_weather as weather, loading_state as state

CORNERS = np.array(list(product((0,1),repeat=3)))
SIGN = 2*CORNERS-1
OMEGA = 2*np.pi/(3600*np.array([12.420601,12.]))
CENTERS = (2,6)


def read_grids():
    """Pinned inputs, also used in the layered Hankel calculation."""
    def grid(name,dtype,shape):
        path = state.CACHE/(name+".bin")
        meta = json.loads((state.STUDY/(name+".json")).read_text())
        weather.check_file(path,meta["outputs"][path.name])
        return np.memmap(path,dtype=dtype,mode="r",shape=shape)
    ocean = grid("ocean","<c8",(1441,2880,4))
    bathy = grid("bathy",">f4",(2160,4320))
    crust = grid("crust","<u2",(180,360,7,4))
    frame = json.loads((state.CACHE/"east.json").read_text())["slab_grid"]
    slab = np.asarray([[r or [np.nan,np.nan] for r in row] for row in frame])
    if slab.shape!=(201,201,2):
        raise ValueError("unexpected Slab2 window")
    return SimpleNamespace(ocean=ocean,bathy=bathy,crust=crust,slab=slab)


def mesh(fine=False,wide=False):
    inner = np.arange(0.,181.,22.5 if fine else 30.)
    outer = [225,275,360,500,680,850] if fine else [245,340,500,680,850]
    if wide:
        outer += [1100,1450]
    half = np.r_[inner,outer]
    h = np.r_[-half[:0:-1],half]
    z = np.r_[0.,10.,20.,30.,np.arange(45.,181.,15. if fine else 20.),215.,280.,390.,570.,850.]
    if wide:
        z = np.r_[z,1100.,1450.]
    return (h,h,z)


def corners(axes):
    shape = tuple(map(len,axes))
    nodes = np.arange(np.prod(shape)).reshape(shape)
    base = nodes[:-1,:-1,:-1].ravel()
    offsets = nodes[tuple(CORNERS.T)]
    return base[:,None]+offsets


def gradients():
    """Exact integrals of d_i N_a d_j N_b on the trilinear unit cube."""
    g = np.ones((3,3,8,8))
    for i,j,k in product(range(3),repeat=3):
        a = SIGN[:,k]
        if i==j==k:
            factor = np.outer(a,a)
        elif k==i:
            factor = a[:,None]/2.
        elif k==j:
            factor = a[None,:]/2.
        else:
            factor = (3.+np.outer(a,a))/12.
        g[i,j] *= factor
    return g


def stiffness(axes,lam,mu,rho):
    """Isotropic stiffness, diagonal lumped mass and roller constraints."""
    conn = corners(axes)
    count = np.prod(list(map(len,axes)))
    length = np.stack([a.ravel() for a in np.meshgrid(*map(np.diff,axes),indexing="ij")],axis=1)
    volume = np.prod(length,axis=1)
    g = gradients()
    size = np.broadcast_to(np.asarray(lam),tuple(len(a)-1 for a in axes)).size
    if size!=len(conn):
        raise ValueError("invalid material shape")
    l,m = [np.broadcast_to(v,tuple(len(a)-1 for a in axes)).ravel() for v in (lam,mu)]
    if np.any(m<=0.) or np.any(l+2*m/3<=0.):
        raise ValueError("unstable elastic moduli")
    row = np.repeat(conn,8,axis=1).ravel().astype(np.int32)
    col = np.tile(conn,(1,8)).ravel().astype(np.int32)
    def matrix(a):
        return sparse.coo_matrix((a.ravel(),(row,col)),shape=(count,count)).tocsr()
    diag = np.zeros((len(conn),8,8))
    for i in range(3):
        diag += (m*volume/length[:,i]**2)[:,None,None]*g[i,i]
    blocks = [[None]*3 for _ in range(3)]
    for i in range(3):
        for j in range(i,3):
            w = volume/(length[:,i]*length[:,j])
            v = (l*w)[:,None,None]*g[i,j]+(m*w)[:,None,None]*g[j,i]
            blocks[i][j] = matrix(v+diag if i==j else v)
            if j!=i:
                blocks[j][i] = blocks[i][j].T
    k = sparse.bmat(blocks,format="csr")
    k.eliminate_zeros()
    density = np.broadcast_to(rho,tuple(len(a)-1 for a in axes)).ravel()
    mass = np.bincount(conn.ravel(),weights=np.repeat(density*volume/8.,8))
    free = np.ones((3,*map(len,axes)),bool)
    free[:,:,:,-1] = False
    free[0,[0,-1]] = False
    free[1,:,[0,-1]] = False
    return k,np.tile(mass,3),free.ravel()


def solve(k,mass,free,force,frequency,rtol=2.e-8,start=None):
    """Parallel independent diagonally scaled CG solves for real quadratures."""
    a = k[free,:][:,free]
    b = force[free]
    inertia = mass[free,None]*frequency[None,:]**2
    diagonal = a.diagonal()[:,None]-inertia
    def mv(v):
        return a @ v-inertia*v
    def dot(u,v):
        return np.einsum("ij,ij->j",u,v)
    u = np.zeros_like(b) if start is None else start[free].copy()
    r = b-mv(u)
    tolerance = rtol**2*dot(b,b)
    d = r/diagonal
    energy = dot(r,d)
    for it in range(1500):
        active = dot(r,r)>tolerance
        if not active.any():
            break
        kd = mv(d)
        denom = dot(d,kd)
        if np.any(denom[active]<=0.):
            raise ValueError("non-positive stiffness at this frequency")
        alpha = np.divide(energy,denom,out=np.zeros_like(energy),where=active)
        u += d*alpha
        r -= kd*alpha
        z = r/diagonal
        change = dot(r,z)
        beta = np.divide(change,energy,out=np.zeros_like(change),where=active)
        d = z+beta*d
        energy = change
    residual = b-mv(u)
    error = np.sqrt(dot(residual,residual)/np.maximum(dot(b,b),1.e-30)).max()
    if not np.isfinite(error) or error>rtol*1.05:
        raise ValueError(f"elastic residual {error}")
    out = np.zeros_like(force)
    out[free] = u
    return out,dict(steps=it,residual=error)


def centers(axes):
    return tuple(.5*(v[:-1]+v[1:]) for v in axes)


def coordinates(lat,east,south):
    """Great circle offset, matching elastic.rs."""
    p = np.radians(lat)
    r = np.hypot(east,south)
    v = np.cos(r/6371.)
    f = np.sinc(r/(np.pi*6371.))/6371.
    a = np.cos(p)*v+np.sin(p)*f*south
    b = f*east
    c = np.sin(p)*v-np.cos(p)*f*south
    return np.degrees(np.arctan2(c,np.hypot(a,b))),127.+np.degrees(np.arctan2(b,a))


def xyz(lat,lon,depth,center,grids):
    p,q,l = np.radians(lat),np.radians(center),np.radians(lon-127.)
    east = np.cos(p)*np.sin(l)
    south = np.sin(q)*np.cos(p)*np.cos(l)-np.cos(q)*np.sin(p)
    arc = np.arcsin(np.hypot(east,south))
    k = 6371./np.sinc(arc/np.pi)
    h = map_coordinates(grids.bathy,[(lat+90.)*12.-.5,lon*12.-.5],order=1)/1000.
    return np.column_stack([east*k,south*k,depth+h])


def load(axes,center,grids):
    """Consistent nodal load by composite quadrature on the top face."""
    horizontal = axes[0]
    # Sample at most 4 km apart in the 500 km disk. Split pressure
    # linearly between both bounding nodes of each horizontal interval.
    points = np.arange(-498.,500.,4.)
    east,south = np.meshgrid(points,points,indexing="ij")
    use = east**2+south**2<=500.**2
    lat,lon = coordinates(center,east[use],south[use])
    y,x = (90.-lat)*8.,lon*8.
    pressure = np.zeros((len(y),2),complex)
    for i,j in product((0,1),repeat=2):
        w = (1.-abs(y%1-i))*(1.-abs(x%1-j))
        raw = grids.ocean[y.astype(int)+i,x.astype(int)+j,:2]
        pressure += np.where(np.isfinite(raw),raw,0.)*w[:,None]
    pressure *= 1025.*9.81
    force = np.zeros((3,*map(len,axes),4))
    pos = np.interp(points,horizontal,np.arange(len(horizontal)))
    a,b = np.meshgrid(pos,pos,indexing="ij")
    a,b = a[use],b[use]
    for i,j in product((0,1),repeat=2):
        area = 16.*(1.-abs(a%1-i))*(1.-abs(b%1-j))
        np.add.at(force[2,:,:,0],(a.astype(int)+i,b.astype(int)+j),
                  np.column_stack([pressure.real,pressure.imag])*area[:,None])
    return force.reshape(-1,4)


def material(axes,center,grids,case):
    """Volume-average each CRUST1 column through the cell's depth range."""
    a,b,z = centers(axes)
    if case=="uniform":
        return tuple(np.full((len(a),len(b),len(z)),v) for v in (35.,35.,3.))
    lat,lon = coordinates(center,*np.meshgrid(a,b,indexing="ij"))
    layers = grids.crust[(90.-lat).astype(int),(lon+180.).astype(int)]/100.
    h,vp,vs,rho = layers.transpose(3,0,1,2)
    mu = rho*vs**2
    lam = rho*vp**2-2.*mu
    bottoms = h.cumsum(axis=2)
    bottoms[:,:,-1] = axes[2][-1]
    tops = np.concatenate([np.zeros_like(bottoms[:,:,:1]),bottoms[:,:,:-1]],axis=2)
    dz = np.diff(axes[2])
    f = np.maximum(0.,np.minimum(bottoms[...,None],axes[2][1:])-
                   np.maximum(tops[...,None],axes[2][:-1]))/dz
    if not np.allclose(f.sum(axis=2),1.):
        raise ValueError("incomplete rock column")
    result = [np.einsum("ijk,ijkl->ijl",v,f) for v in (lam,mu,rho)]
    if case=="layered":
        near = np.hypot(a[:,None],b[None,:])<100.
        return tuple(np.broadcast_to(v[near].mean(axis=0),v.shape) for v in result)
    if case=="crust":
        return tuple(result)
    if case!="slab":
        raise ValueError("unknown elastic case")
    # Nearest 0.1 degree Slab2 sample, with no extension beyond coverage.
    iy,ix = np.rint(10.*(lat+6)).astype(int),np.rint(10.*(lon-117)).astype(int)
    valid = (iy>=0)&(ix>=0)&(iy<201)&(ix<201)
    depth,n = grids.slab[iy.clip(0,200),ix.clip(0,200)].transpose(2,0,1)
    elevation = map_coordinates(grids.bathy,[(lat+90.)*12.-.5,lon*12.-.5],order=1)/1000.
    top = depth+elevation
    lower = top+50./n
    fraction = np.maximum(0.,np.minimum(axes[2][1:],lower[...,None])-
                          np.maximum(axes[2][:-1],top[...,None]))/dz
    contrast = 1.+.1*np.where(valid[...,None],np.nan_to_num(fraction),0.)
    return result[0]*contrast,result[1]*contrast,result[2]


def stress(axes,displacement,lam,mu):
    """Recover the symmetric stress at element centers before interpolation."""
    conn = corners(axes)
    local = displacement.reshape(3,-1,4)[:,conn,:]
    size = np.stack([a.ravel() for a in np.meshgrid(*map(np.diff,axes),indexing="ij")],axis=1)
    strain = np.einsum("icaw,aj->cijw",local,SIGN)/(4.*size[:,None,:,None])
    tensor = mu.ravel()[:,None,None,None]*(strain+strain.swapaxes(1,2))
    normal = lam.ravel()[:,None]*np.trace(strain,axis1=1,axis2=2)
    for i in range(3):
        tensor[:,i,i] += normal
    return tensor.reshape(*lam.shape,3,3,4)


def resolve(tensor,planes):
    """Rotate local up,south,east into east,south,down."""
    n = planes[:,:,[2,1,0]]*np.array([1.,1.,-1.])
    block = np.einsum("nai,nijw,nbj->nabw",n,tensor,n)
    p = -.5*np.trace(tensor,axis1=1,axis2=2)/3.
    cfs = block[:,0,1]+.6*(.5*(block[:,0,0]+block[:,1,1])+p)
    return cfs[:,:2]+1j*cfs[:,2:]


def run(axes,center,grids,case,positions,planes,inertia=False):
    lam,mu,rho = material(axes,center,grids,case)
    k,mass,free = stiffness(axes,lam,mu,rho)
    force = load(axes,center,grids)
    out = {}
    u = None
    for key,w in [(case,np.zeros(4))]+([("dynamic",np.tile(OMEGA,2))] if inertia else []):
        u,diag = solve(k,mass,free,force,w,start=u)
        tensors = stress(axes,u,lam,mu)
        local = RegularGridInterpolator(centers(axes),tensors)(positions)
        out[key] = (resolve(local,planes),dict(dof=int(free.sum()),**diag))
    return out


def generate():
    """Compute ignored receiver coefficients on a common domain per site."""
    grids = read_grids()
    targets = json.loads((state.CACHE/"east.json").read_text())["targets"]
    panel = json.loads((state.CACHE/"downdip.json").read_text())["targets"]
    by_time = {r["time"]:r for r in panel}
    planes = np.array([by_time[r["time"]]["planes"] for r in targets])
    times,lat,lon,depth = np.array([[r[k] for k in ("time","lat","lon","depth")] for r in targets]).T
    diagnostics,results = {},{}
    from concurrent.futures import ThreadPoolExecutor

    def task(pair):
        center,name = pair
        mask = np.floor(lat+.5)==center
        positions = xyz(lat[mask],lon[mask],depth[mask],center,grids)
        axes = mesh(fine=name=="fine",wide=name=="wide")
        case = name if name not in ("fine","wide") else "slab"
        sim = run(axes,center,grids,case,positions,planes[mask],name=="slab")
        print(center,name,[diag for _,diag in sim.values()],flush=True)
        return center,mask,{(name if key==case else key):v for key,v in sim.items()}

    with ThreadPoolExecutor(max_workers=3) as pool:
        jobs = product(CENTERS,["uniform","slab","fine","wide","layered","crust"])
        for center,mask,sim in pool.map(task,jobs):
            for key,(values,diag) in sim.items():
                results.setdefault(key,np.full((len(times),2),np.nan,complex))[mask] = values
                diagnostics.setdefault(str(center),{})[key] = diag
    path = state.CACHE/"east-fem.json"
    path.write_text(json.dumps(dict(times=times.tolist(),diagnostics=diagnostics,
        coefficients={k:np.stack([v.real,v.imag],axis=-1).tolist() for k,v in results.items()}),
        allow_nan=False))


if __name__=="__main__":
    generate()
