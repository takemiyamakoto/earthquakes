"""Verify archived coverage of the seven UTC days without using it in any fit."""
from datetime import datetime,timedelta
import subprocess
import sys
import numpy as np
from netCDF4 import Dataset
from shared import CACHE, HERE, RESULTS, DATES, dump, read, sha, check_inputs
from records import hourly

BASE = "https://www.star.nesdis.noaa.gov/pub/sod/lsa/rads/data/"
PIN = HERE/"archive-sources.json"


def track_dates():
    for day,cycle in zip(DATES[:2],[39,95],strict=True):
        for track in (88,177):
            yield day,f"txp{track:04d}c{cycle:03d}.nc"
    for day in DATES[2:]:
        mid = datetime.fromisoformat(day)+timedelta(hours=12)
        for track in (88,177):
            t1 = datetime(2016,2,20,20,27,32)+timedelta(days=(track-88)*9.9156/254)
            cycle = 1+round((mid-t1).total_seconds()/86400/9.9156)
            yield day,f"j3p{track:04d}c{cycle:03d}.nc"


def sources():
    for day,name in track_dates():
        yield name,BASE+name[:2]+"/a/"+name[7:11]+"/"+name
    for code in (434366,434368):
        yield f"woce-{code}.tab",f"https://doi.pangaea.de/10.1594/PANGAEA.{code}?format=textfile"


def acquire():
    for name,url in sources():
        path = CACHE/name
        if not path.exists():
            print("Fetching",name,flush=True)
            pending = path.with_suffix(".partial")
            subprocess.run(["curl","-fsSL","--retry","2","--max-time","30",url,"-o",pending],check=True)
            pending.rename(path)


def inspect(name):
    with Dataset(CACHE/name) as f:
        v = f.variables
        if v["ssha"].units!="m" or v["dist_coast"].units!="km":
            raise ValueError("altimeter units changed")
        bad = ("attitude_bad","alt_land","alt_non_ocean","rad_land","alt_rain_or_ice",
               "rad_rain_or_ice","range_suspect","orbit_degraded")
        flags = v["flags"]
        mask = sum(1<<flags.flag_meanings.split().index(x) for x in bad)
        if not np.array_equal(np.array(flags.flag_masks).astype(np.uint16),2**np.arange(16)):
            raise ValueError("unexpected flag convention")
        valid = ((v["surface_type"][:]==0)&(v["dist_coast"][:]>=10)&
                 (abs(v["ssha"][:])<=2)&((flags[:].astype(np.uint16)&mask)==0)).filled(False)
        lat = np.deg2rad(v["lat"][:][valid])
        dlon = np.deg2rad(v["lon"][:][valid]-127)
        locations = {}
        for center in [2,6]:
            y = np.deg2rad(center)
            km = 6371*np.arccos(np.clip(np.cos(y)*np.cos(lat)*np.cos(dlon)+np.sin(y)*np.sin(lat),-1,1))
            locations[str(center)] = dict(within_100=int((km<=100).sum()),within_250=int((km<=250).sum()),
                                        nearest_km=float(km.min()) if len(km) else None)
        return dict(equator_utc=f.equator_time,centers=locations)


def gauges():
    hours,z,_ = hourly("372a")
    rows = {}
    for day,n in zip(DATES[:2],[434366,434368],strict=True):
        t,y = [],[]
        for line in (CACHE/f"woce-{n}.tab").read_text().splitlines():
            if line.startswith(day[:4]+"-"):
                a,b = line.split()
                t.append(np.datetime64(a,"h").astype(int))
                y.append(float(b))
        common,j,k = np.intersect1d(t,hours,return_indices=True)
        rows[day] = dict(in_vintage=len(t),common=len(common),
                         on_day=int((np.array(t)//24==np.datetime64(day,"D").astype(int)).sum()),
                         extra_hours=len(t)-len(common),maximum_absolute_difference_m=abs(np.array(y)[j]-z[k]).max())
    return rows


def audit():
    check_inputs()
    if (HERE/"ARCHIVES.sha256").read_text().split()[0]!=sha(HERE/"ARCHIVES.md"):
        raise ValueError("inventory design changed")
    records = read(PIN)
    for name,url in sources():
        r = records["inputs"][name]
        if r["url"]!=url or r["sha256"]!=sha(CACHE/name):
            raise ValueError(f"archive digest differs {name}")
    out = dict(sources_sha256=sha(PIN),design_sha256=sha(HERE/"ARCHIVES.md"),gauges=gauges(),
               passes=[dict(day=day,file=name,**inspect(name)) for day,name in track_dates()])
    dump(RESULTS/"inventory.json",out)


if __name__=="__main__":
    if "--fetch" in sys.argv:
        acquire()
    audit()
