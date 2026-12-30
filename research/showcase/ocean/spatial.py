"""Complex shallow-water fields, matched footprint and conservative nodal loads."""
from types import SimpleNamespace
from itertools import product

import numpy as np
from scipy import ndimage, sparse

from shared import NAMES, HOURS, pair, read, PRIOR
from scripts import loading_east_fem as fem, loading_east_resonance as water

# Match the original frequencies exactly for the two common waves.
CPD = np.r_[water.M2, water.S2, 24/HOURS[2:]]
PA_PER_M = 1025*9.81
MAIN = "w3_d18"
EXPERIMENTS = {f"w{w}_d{d}": (w, d, 8, "base") for w,d in product([3,5],[18,72])}
EXPERIMENTS.update(flat_depth=(3,18,8,"flat"), atlas_coast=(3,18,8,"atlas"),
                   fine_water=(3,18,16,"base"))


def atlas(grids, lat, lon, normalize=False):
    """Interpolate the four complex heights. Zero on dry nodes for loading."""
    y,x = (90-lat)*8, lon*8
    h = np.zeros((*lat.shape,4),complex)
    wet = np.zeros_like(lat)
    for i,j in product((0,1),repeat=2):
        w = (1.-abs(y%1-i))*(1.-abs(x%1-j))
        raw = grids.ocean[y.astype(int)+i, x.astype(int)+j]
        h += np.nan_to_num(raw)*w[...,None]
        wet += w*np.isfinite(raw).all(axis=-1)
    if normalize:
        h /= np.maximum(wet[...,None],1e-9)
    return h, wet


def basin(grids, center, width, res, variant):
    """Force connected wet edges only. Use ETOPO or the atlas coastline."""
    a = np.arange(-width*res,width*res+1)/res
    lat,lon = np.meshgrid(a+center,a+127,indexing="ij")
    z = ndimage.map_coordinates(grids.bathy,[(90+lat)*12-.5,lon*12-.5],order=1,output=float)
    got, ww = atlas(grids,lat,lon,True)
    depth = np.where((ww>=.5)&(z<0),-z,0.)
    if variant == "atlas":
        depth = np.where(ww>=.5,np.maximum(-z,10.),0.)
    if variant == "flat":
        depth[depth>0] = depth[depth>0].mean()
    edge = np.ones(z.shape,bool)
    edge[1:-1,1:-1] = False
    labels,_ = ndimage.label(depth>0)
    depth[~np.isin(labels,np.unique(labels[edge&(depth>0)]))] = 0
    wet = depth>0
    c = np.cos(np.deg2rad(center))
    r = np.hypot(lat-center,(lon-127.)*c)*water.DEGREE/1000
    model = water.Basin(depth,water.DEGREE*c/res,water.DEGREE/res,
                        2*water.OMEGA*np.sin(np.deg2rad(center)),edge)
    return SimpleNamespace(wet=wet,model=model,lat=lat[wet],lon=lon[wet],r=r[wet],
                           got=got[wet],width=width,res=res,center=center)


def solve(b, drag, delta=0):
    """Solve each constituent with its own fixed forcing pattern."""
    m = b.model
    fields, errors = [], []
    for i,f in enumerate(CPD+delta):
        eta = m.solve(f,drag,b.got[m.open,i])
        iw = 2j*np.pi*f/86400.
        d = iw+1/(3600*drag)
        div = (d*m.laplace + m.f*m.turn) @ eta
        storage = iw*(d*d+m.f*m.f)/water.GRAVITY*eta[m.free]
        errors.append(np.linalg.norm(div+storage)/np.linalg.norm(storage))
        fields.append(eta)
    if max(errors)>1.e-6:
        raise ValueError("shallow water continuity residual")
    return np.column_stack(fields), max(errors)


def footprint(center, axes, grids, step=4):
    xs = np.arange(-500+step/2,500,step)
    e,s = np.meshgrid(xs,xs,indexing="ij")
    r = np.hypot(e,s)
    use = r<=500
    lat,lon = fem.coordinates(center,e[use],s[use])
    p = np.interp(xs,axes[0],np.arange(len(axes[0])))
    a,b = [u[use] for u in np.meshgrid(p,p,indexing="ij")]
    idx = np.arange(3*np.prod(list(map(len,axes)))).reshape(3,*map(len,axes))
    weights = []
    for i,j in product([0,1],repeat=2):
        area = step**2*(1-abs(a%1-i))*(1-abs(b%1-j))
        rows = idx[2,a.astype(int)+i,b.astype(int)+j,0]
        weights.append(sparse.csr_matrix((area,(rows,np.arange(len(rows)))),
                                         shape=(idx.size,len(rows))))
    transfer = sum(weights)
    if not np.allclose(transfer.sum(axis=0),step**2,rtol=1.e-13):
        raise ValueError("nonconservative surface load")
    return SimpleNamespace(r=r[use],lat=lat,lon=lon,got=atlas(grids,lat,lon)[0],
                           transfer=transfer,step=step)


def sample(box, eta, disk):
    """Use zero water at dry nodes inside the regional solution only."""
    y = (disk.lat-box.center+box.width)*box.res
    x = (disk.lon-127.+box.width)*box.res
    interior = (np.maximum(abs(y/box.res-box.width),abs(x/box.res-box.width))<=box.width)
    grid = np.zeros((*box.wet.shape,4),complex)
    grid[box.wet] = eta
    interp = np.stack([ndimage.map_coordinates(grid[...,i],[y,x],order=1) for i in range(4)],axis=1)
    return interp,interior


def validate(b, eta, gauge, solver_residual):
    """Compare modeled water height to one coastal station never used as forcing."""
    lat,lon = gauge
    d = water.DEGREE/1000*np.hypot(b.lat-lat,(b.lon-lon)*np.cos(np.deg2rad(lat)))
    i = np.argmin(d)
    if b.model.open[i]:
        raise ValueError("gauge must be strictly interior")
    inner = b.r<=100.
    z = b.got[inner]
    ratios = eta[inner].mean(axis=0)/z.mean(axis=0)
    return dict(open_nodes=int(b.model.open.sum()),wet_nodes=len(eta),
                continuity_relative_norm=solver_residual,
                interior_complex_rms_fraction=water.rms(eta[inner]-z)/water.rms(z),
                model_over_atlas=pair(ratios),station_nearest_wet_km=d[i],
                station_model=pair(eta[i]),station_atlas=pair(b.got[i]))


def fields(grids,center,axes,gauge,small=False):
    disk = footprint(center,axes,grids)
    loads, diagnostics = {}, {}
    def save(name, h):
        p = PA_PER_M*h
        force = disk.transfer @ p
        if not np.allclose(force.sum(axis=0),disk.step**2*p.sum(axis=0),rtol=1.e-11):
            raise ValueError("unbalanced pressure quadrature")
        loads[name] = force
    save("atlas",disk.got)
    old = fem.load(axes,center,grids)
    if not np.allclose(loads["atlas"][:,:2],old[:,:2]+1j*old[:,2:],rtol=1.e-11,atol=1.e-8):
        raise ValueError("different finite element load")
    prior = next(a for a in read(PRIOR/"east-results.json")["ocean"]["sites"] if a["lat"]==center)
    for name,(width,drag,res,variant) in EXPERIMENTS.items():
        if small and name!=MAIN:
            continue
        b = basin(grids,center,width,res,variant)
        solutions = [(name,*solve(b,drag))]
        if name==MAIN and not small:
            for delta in (.2,.1,.05):
                left,e1 = solve(b,drag,-delta)
                right,e2 = solve(b,drag,delta)
                solutions.append((f"shoulder_{delta}",(left+right)/2,max(e1,e2)))
        for key,eta,err in solutions:
            diagnostics[key] = validate(b,eta,gauge,err)
            if key==name and res==8 and variant=="base":
                prev = next(a for a in prior["runs"] if a["half_width_deg"]==width
                            and a["drag_hours"]==drag)
                for i,tide in enumerate(NAMES[:2]):
                    if not np.allclose(diagnostics[key]["model_over_atlas"][i],
                                       prev[tide]["model_to_got"],rtol=0,atol=1.e-9):
                        raise ValueError("did not reproduce disk response")
            water_field,interior = sample(b,eta,disk)
            for radius in [100,250,500]:
                # Outside the box retain GOT. Apply the complex ratio only to
                # the identical interpolated load points in the disk control.
                region = interior&(disk.r<=radius)
                inner = b.r<=radius
                ratio = eta[inner].mean(axis=0)/b.got[inner].mean(axis=0)
                for kind,z in (("field",water_field),("disk",disk.got*ratio)):
                    save(f"{key}_{kind}_{radius}",np.where(region[:,None],z,disk.got))
            if key==MAIN:
                # Isolate the affected portion for a later observed-ratio sensitivity.
                save("inner_only",np.where((disk.r<=100)[:,None],water_field,0.))
    return loads,diagnostics
