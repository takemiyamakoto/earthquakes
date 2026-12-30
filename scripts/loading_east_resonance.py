"""Regional barotropic response around the two 127 E cells.

Hold the complex ocean height on each open edge fixed and change only
frequency. The interior amplitudes and phases of GOT5.5 enter validation
only. The forced solutions omit local tidal potential, self-attraction,
loading feedback, baroclinic conversion and frequency-dependent exterior
radiation. The finite box is a sensitivity test, not a normal-mode fit.
"""
import json

import numpy as np
from scipy import ndimage, sparse
from scipy.sparse.linalg import splu

if __package__:
    from . import loading_bathy as bathy, loading_ocean as ocean
else:
    import loading_bathy as bathy, loading_ocean as ocean

DAY = 86400.
GRAVITY = 9.81
OMEGA = 7.292115e-5
DEGREE = 6371000.*np.pi/180.
M2 = 1.9322736
S2 = 2.
FREQUENCY = np.unique(np.round(np.r_[np.arange(1.5,2.51,.05),M2-.2,M2,M2+.2],8))


def operators(depth,dx,dy):
    """Conservative C-grid on wet cells with a rigid coastline.

    Rows increase northward. B is a positive east/north face derivative
    weighted by sqrt(harmonic mean depth). A averages incident faces at a
    node. The cross terms are paired skew transposes. Missing coastal
    faces have zero transport. Return the isotropic and rotation parts.
    """
    if not np.isfinite(depth).all() or dx<=0. or dy<=0.:
        raise ValueError("invalid grid")
    wet = depth>0.
    n = int(wet.sum())
    if not n:
        raise ValueError("empty basin")
    ids = np.full(wet.shape,-1)
    ids[wet] = np.arange(n)
    h = depth[wet]

    def face(a,b,step):
        use = (a>=0)&(b>=0)
        i,j = a[use],b[use]
        height = 2*h[i]*h[j]/(h[i]+h[j])
        scale = np.sqrt(height)/step
        row = np.tile(np.arange(len(i)),2)
        col = np.r_[i,j]
        grad = sparse.csr_matrix((np.r_[-scale,scale],(row,col)),shape=(len(i),n))
        mean = sparse.csr_matrix((np.full(len(row),.5),(col,row)),shape=(n,len(i)))
        return grad.T @ grad,mean @ grad

    xx,x = face(ids[:,:-1],ids[:,1:],dx)
    yy,y = face(ids[:-1],ids[1:],dy)
    xy = x.T @ y
    return (xx+yy).tocsc(),(xy-xy.T).tocsc()


class Basin:
    def __init__(self,depth,dx,dy,coriolis,edge):
        wet = depth>0.
        self.open = edge[wet]
        self.free = ~self.open
        self.f = coriolis
        if not self.open.any() or not self.free.any():
            raise ValueError("need both forced and free wet nodes")
        a,b = operators(depth,dx,dy)
        self.laplace,self.turn = (v[self.free] for v in (a,b))
        self.mass = sparse.eye(int(self.free.sum()),format="csc")

    def forced(self,k,mass,boundary):
        if boundary.shape[0]!=self.open.sum():
            raise ValueError("invalid boundary length")
        lhs = k[:,self.free]+mass*self.mass
        rhs = -(k[:,self.open] @ boundary)
        eta = np.empty((len(self.open),*boundary.shape[1:]),complex)
        eta[self.open] = boundary
        eta[self.free] = splu(lhs.astype(complex).tocsc(),permc_spec="MMD_AT_PLUS_A").solve(rhs)
        return eta

    def solve(self,frequency,drag_hours,boundary):
        """exp(+i omega t), complex prescribed elevation in metres.

        Momentum gives depth transport proportional to minus
        [[D, f],[-f, D]] grad(eta) / (D²+f²), D = drag + i omega.
        Substitute into i omega eta + div(transport) = 0.
        """
        if frequency<=0. or drag_hours<=0.:
            raise ValueError("invalid frequency or drag")
        iw = 2j*np.pi*frequency/DAY
        d = iw+1./(3600.*drag_hours)
        k = d*self.laplace+self.f*self.turn
        return self.forced(k,iw*(d*d+self.f*self.f)/GRAVITY,boundary)


def read():
    def grid(module,key,kind,shape):
        path = ocean.CACHE/key
        ocean.verify(path,json.loads(module.MANIFEST.read_text())["outputs"][key])
        return np.memmap(path,dtype=kind,mode="r",shape=shape)

    heights = grid(bathy,"bathy.bin",">f4",(bathy.ROWS,bathy.COLS))
    coefficients = grid(ocean,"ocean.bin","<c8",(ocean.ROWS,ocean.COLS,4))
    return heights,coefficients


def environment(grids,center,half_width):
    """Sample ETOPO at GOT5.5 nodes. Only these two regional boxes are used."""
    heights,coefficients = grids
    a = np.arange(-8*half_width,8*half_width+1)/8.
    lat,lon = np.meshgrid(a+center,a+127.,indexing="ij")
    z = ndimage.map_coordinates(heights,[(90.+lat)*12.-.5,lon*12.-.5],order=1,output=float)
    got = coefficients[((90.-lat)*8.).astype(int),(lon*8.).astype(int),:2].astype(complex)
    depth = np.where(np.isfinite(got).all(axis=2)&(z<0.),-z,0.)
    edge = np.ones(z.shape,bool)
    edge[1:-1,1:-1] = False
    labels,_ = ndimage.label(depth>0.)
    depth[~np.isin(labels,np.unique(labels[edge&(depth>0.)]))] = 0.
    wet = depth>0.
    c = np.cos(np.deg2rad(center))
    disk = np.hypot((lat-center),(lon-127.)*c)*DEGREE<=100000.
    if (disk&edge).any() or not (disk&wet).any():
        raise ValueError("unsupported interior")
    model = Basin(depth,DEGREE*c/8.,DEGREE/8.,2*OMEGA*np.sin(np.deg2rad(center)),edge)
    return model,got[wet],disk[wet]


def rms(value):
    return np.sqrt(np.mean(abs(value)**2,axis=0))


def pair(z):
    return [float(z.real),float(z.imag)]


def diagnostic(freq,reference,model,mean,gain):
    def index(value):
        return int(np.flatnonzero(np.isclose(FREQUENCY,value,rtol=0,atol=1.e-9)).item())

    i = index(freq)
    left,right = index(freq-.2),index(freq+.2)
    smooth = (mean[left]+mean[right])/2.
    observed = reference.mean()
    if min(abs(mean[i]),abs(observed))<1.e-10:
        raise ValueError("undefined central phase")
    scale = mean[i]/observed
    return dict(model_to_got=pair(scale),smooth_to_model=pair(smooth/mean[i]),
                smooth_to_got=pair(smooth/observed),phase_error_deg=float(np.angle(scale,deg=True)),
                disk_rms_error_fraction=float(rms(model-reference)/rms(reference)),
                gain=gain.tolist(),gain_at=float(gain[i]),peak_cpd=float(FREQUENCY[gain.argmax()]),
                gain_over_shoulders=float(2*gain[i]/(gain[left]+gain[right])),
                m2_over_s2=float(gain[index(M2)]/gain[index(S2)]),
                m2_minus_s2_deg=float(np.angle(mean[index(M2)]/mean[index(S2)],deg=True)))


def sweep(model,got,disk,drag):
    """Independent fixed boundary patterns at all frequencies, evaluated together."""
    boundary = got[model.open]
    # Compare against depth-weighted harmonic interpolation, without
    # acceleration, rotation or wave propagation.
    interpolated = model.forced(model.laplace,0.,boundary)[disk]
    region = np.stack([model.solve(f,drag,boundary)[disk] for f in FREQUENCY])
    out = dict(drag_hours=drag,disk_nodes=int(disk.sum()),wet_nodes=len(got),
               open_nodes=len(boundary))
    for j,(label,f) in enumerate((("M2",M2),("S2",S2))):
        eta = region[:,:,j]
        z = eta[np.argmin(abs(FREQUENCY-f))]
        gain = rms(eta.T)/rms(boundary[:,j])
        out[label] = diagnostic(f,got[disk,j],z,eta.mean(axis=1),gain)
        out[label]["interpolation_error_fraction"] = float(
            rms(interpolated[:,j]-got[disk,j])/rms(got[disk,j]))
    return out


def compare():
    grids = read()
    sites = []
    for lat in (2,6):
        runs = []
        for width in (3,5):
            model,got,disk = environment(grids,lat,width)
            for drag in (18,72):
                runs.append(dict(half_width_deg=width,**sweep(model,got,disk,drag)))
        sites.append(dict(lat=lat,lon=127,runs=runs))
    return dict(frequency_cpd=FREQUENCY.tolist(),m2_cpd=M2,s2_cpd=S2,disk_km=100,sites=sites)


if __name__=="__main__":
    print(json.dumps(compare(),indent=2,sort_keys=True,allow_nan=False))
