"""Nodal-aware Greenwich harmonics from pinned gauges and DART, in metres."""
from calendar import isleap
import numpy as np
from netCDF4 import Dataset

from shared import CACHE, DATES, DRAWS, RESULTS, HOURS, NAMES, SEED, check_inputs, dump, pair

EPOCHS = {"early": (1990,1999), "middle": (2000,2013), "late": (2014,2025)}
COAST = {2:("033a","033a"), 6:("372a","372b")}
STATIONS = {"033a":"Bitung", "372a":"Davao A", "372b":"Davao B",
            "007b":"Malakal", "52405":"DART Philippine Sea"}
YEARS = (2007,2010,2014,2016,2020,2024)


def nodal(t):
    """Vectorized elastic.rs / ephem.rs for 1990–2025. t in days after Unix epoch."""
    dt = np.interp(1970+t/365.2425,np.arange(1985,2031,5),
                   [54.3,56.9,60.8,63.8,64.7,66.1,67.6,69.4,69.1,69.2])
    c = (t+dt/86400-10957.5)/36525
    def poly(*coefs):
        return np.polynomial.polynomial.polyval(c,coefs)%360
    lon = poly(218.3164477,481267.88123421,-.0015786,1/538841,-1/65194000)
    D = poly(297.8501921,445267.1114034,-.0018819,1/545868,-1/113065000)
    n = np.deg2rad(poly(125.0445479,-1934.1362891,.0020754,1/467441,-1/60616000))
    s,b = np.sin(n),np.cos(n)
    u,d = np.sin(2*n),np.cos(2*n)
    g = 360*(t%1)
    tau = g-D
    a = np.column_stack([1-.037*b,np.ones_like(t),1.006+.115*b-.009*d,1.009+.187*b-.015*d])
    p = np.column_stack([2*tau-2.1*s, 2*g, tau+lon+90-8.9*s+.7*u,
                         tau-lon-90+10.8*s-1.3*u])
    return a*np.exp(1j*np.deg2rad(p))


def basis(t):
    # N2, K2, P1, Q1 have free annual complex coefficients. Their arbitrary
    # absolute phase is immaterial because these are nuisance regressors.
    speed = np.array([28.4397295,30.0821373,14.9589314,13.3986609])
    nuisance = np.exp(1j*np.deg2rad(t[:,None]*24*speed))
    return np.column_stack([nodal(t),nuisance])


def hourly(code):
    if code=="52405":
        hours,values = [],[]
        for year in YEARS:
            data = np.loadtxt(CACHE/f"52405t{year}.txt.gz")
            # Type 1 only so that event-triggered telemetry does not receive
            # disproportionate weight. Use the sample exactly on each UTC hour.
            y,m,d,h,mm,ss,kind,z = data.T
            ok = (kind==1)&(mm==0)&(ss==0)&(z>5000)&(z<6500)
            start = np.datetime64(str(year)+"-01-01","D")
            offset = np.arange(start,np.datetime64(str(year+1)+"-01-01","D"),dtype="datetime64[M]")
            days = offset.astype("datetime64[D]").astype(int)[m[ok].astype(int)-1]+d[ok]-1
            hours.extend(days*24+h[ok])
            values.extend(z[ok])
        return np.array(hours,dtype=int),np.array(values),[12.992,132.232]
    with Dataset(CACHE/f"h{code}.nc") as f:
        v = f.variables
        if (v["time"].units!="days since 1800-01-01 00:00:00" or
            v["sea_level"].units!="millimeters"):
            raise ValueError("different gauge reference or units")
        start = np.datetime64("1800-01-01","D").astype(int)
        h = (v["time"][:].data+start)*24
        if np.max(abs(h-np.rint(h)))>1.e-5:
            raise ValueError("noninteger gauge clock")
        z = v["sea_level"][:][0].astype(float).filled(np.nan)/1000
        keep = np.isfinite(z)&(v["quality"][:][0].filled(0)==4)
        return np.rint(h[keep]).astype(int),z[keep],[float(v["lat"][0]),float(v["lon"][0])]


def demean(z,group):
    """Eliminate monthly and deployment constants without interpolating gaps."""
    _,idx = np.unique(group,return_inverse=True)
    totals = np.zeros((idx.max()+1,*z.shape[1:]),z.dtype)
    np.add.at(totals,idx,z)
    size = np.bincount(idx).reshape(-1,*([1]*(z.ndim-1)))
    return z-(totals/size)[idx]


def fit(t,z):
    """t integer UTC hour, z in metres. Large DART deployment steps stay separate."""
    month = t.astype("datetime64[h]").astype("datetime64[M]").astype(int)
    breaks = np.cumsum(np.r_[False,abs(np.diff(z))>3])
    group = month+1000*breaks
    b = demean(basis(t/24),group)
    y = demean(z,group)
    X = np.column_stack([b.real,-b.imag])
    c,_,rank,s = np.linalg.lstsq(X,y,rcond=None)
    if rank!=X.shape[1] or s[0]/s[-1]>100:
        raise ValueError("unresolved annual harmonic")
    return c[:8]+1j*c[8:],b,y,dict(steps_over_3m=int(breaks[-1]),
             condition=s[0]/s[-1],residual_m_rms=np.mean((y-X@c)**2)**.5)


def predict(earlier,z,b,y,year):
    """Hold out entire final eligible year, including its phase corrections."""
    pred = earlier.mean(axis=0)
    return dict(year=year,training_years=len(earlier),
                anomaly_m_rms=np.mean(y*y)**.5,
                residual_m_rms=np.mean((y-(b@pred).real)**2)**.5,
                coefficient_error_m=abs(pred[:4]-z[:4]),
                phase_error_deg=np.angle(pred[:4]*z[:4].conj(),deg=True),
                held_phasor_m=pair(z[:4]))


def series(code):
    hours,z,loc = hourly(code)
    if np.any(np.diff(hours)<=0):
        raise ValueError("clock disorder or duplicate hours")
    years = hours.astype("datetime64[h]").astype("datetime64[Y]").astype(int)+1970
    rows = {}
    fits = {}
    available = YEARS if code=="52405" else range(max(1990,min(years)),min(2025,max(years))+1)
    for year in available:
        keep = years==year
        t = hours[keep]
        total = 24*(365+isleap(year))
        first = np.datetime64(f"{year}-01-01","h").astype(int)
        longest = np.diff(np.r_[first-1,t,first+total]).max()-1
        item = dict(valid=len(t),expected=total,longest_gap_h=int(longest),accepted=False)
        if len(t)>=total/2 and t[-1]-t[0]>=180*24:
            coef,b,y,diag = fit(t,z[keep])
            fits[year] = coef
            item.update(diag,accepted=True,amplitude_m=abs(coef[:4]),
                        lag_deg=(-np.angle(coef[:4],deg=True))%360)
            final = year,b,y
        rows[str(year)] = item
    yr,b,y = final
    test = predict(np.stack(list(fits.values())[:-1]),fits[yr],b,y,yr)
    by_date = {d:int(np.sum(hours//24==np.datetime64(d,"D").astype(int))) for d in DATES}
    return dict(name=STATIONS[code],location=loc,years=rows,hours_on_utc_dates=by_date,
                last_year=test), {k:v[:4] for k,v in fits.items()}


def bootstrap(z,rng):
    index = rng.integers(0,len(z),(DRAWS,len(z)))
    return np.concatenate([z.mean(axis=0, keepdims=True),z[index].mean(axis=1)])


def interval(a):
    return np.quantile(a[1:],[.025,.975],axis=0).T if len(a)>1 else None


def level(z):
    deg = np.angle(z[1:]*z[0].conj(),deg=True)
    lag = -np.angle(z[0],deg=True)%360
    return dict(phasor=pair(z[0]),amplitude=abs(z[0]),lag_deg=lag,
                amplitude_95=interval(abs(z)),lag_unwrapped_deg_95=interval(
                    lag-np.vstack([np.zeros(4),deg])))


def change(early,late):
    ratio = late/early
    lag = -np.angle(ratio[0],deg=True)
    delay = (lag-np.angle(ratio*ratio[0].conj(),deg=True))*HOURS/6
    amplitude = abs(late)-abs(early)
    return dict(ratio=pair(ratio[0]),amplitude_change=amplitude[0],
                amplitude_change_95=interval(amplitude),delay_minutes=delay[0],
                delay_minutes_95=interval(delay),
                resolution_80_minutes=2.8*delay[1:].std(axis=0,ddof=1),
                resolution_80_amplitude=2.8*amplitude[1:].std(axis=0,ddof=1),
                clock_sensitivity_minutes_95=np.array(interval(delay))+[-12,12])


def run():
    result = check_inputs()
    rng = np.random.default_rng(SEED)
    stations,series_by_site = {},{}
    for code in STATIONS:
        record,obs = series(code)
        stats = {}
        for key,(a,b) in EPOCHS.items():
            years = [y for y in obs if a<=y<=b]
            if len(years)>=2:
                stats[key] = dict(years=years,**level(bootstrap(np.stack([obs[y] for y in years]),rng)))
            else:
                stats[key] = dict(years=years,unsupported=True)
        stations[code] = dict(**record,epochs=stats)
        series_by_site[code] = obs
    comparisons = {}
    for center,codes in COAST.items():
        epochs = {}
        values = []
        for era,code in zip(("early","late"),codes,strict=True):
            coast,ref = series_by_site[code],series_by_site["007b"]
            a,b = EPOCHS[era]
            years = sorted(y for y in coast if a<=y<=b and y in ref)
            if len(years)<2:
                raise ValueError("insufficient joint annual coverage")
            data = np.stack([[coast[y],ref[y]] for y in years])
            z = bootstrap(data,rng)
            v = {"coast_m":z[:,0],"reference_m":z[:,1],"coast_over_reference":z[:,0]/z[:,1]}
            values.append(v)
            epochs[era] = dict(years=years,station=code,**{k:level(x) for k,x in v.items()})
        delta = {k:change(values[0][k],values[1][k]) for k in values[0]}
        comparisons[str(center)] = dict(epochs=epochs,changes=delta)
    days = 9.9156
    alias = 24/HOURS-np.rint(24/HOURS*days)/days
    result.update(order=NAMES,stations=stations,paired=comparisons,
                  alias=dict(repeat_days=days,alias_days=1/abs(alias),
                             M2_S2_beat_days=1/abs(abs(alias[0])-abs(alias[1]))))
    dump(RESULTS/"gauge-results.json",result)


if __name__=="__main__":
    run()
