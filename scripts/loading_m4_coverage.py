"""Magnitude distributions and station coverage outside the tidal calculation."""
import csv
from pathlib import Path

import numpy as np

if __package__:
    from . import observability as obs
    from .loading_magnitude_pairs import frame
else:
    import observability as obs
    from loading_magnitude_pairs import frame

STATIONS = Path(__file__).resolve().parents[1]/"data/stations.csv"
YEARS = np.arange(1990,2026)
ERA = np.searchsorted([2000,2014],YEARS,side="right")
DAYS = np.array([np.datetime64(str(y)+"-01-01").astype(int) for y in (2000,2014)])


def band(m):
    # Magnitudes in the two underlying tables are predominantly in tenths.
    # The earlier comparison used the entire small.csv band up to 4.75.
    return np.where(m<4.4,0,np.where(m<4.75,1,2))


def assigned(lat,lon,centers):
    cell = np.column_stack([np.floor(lat+.5),(np.floor(lon+.5)+180.)%360.-180.])
    site = np.full(len(lat),-1)
    for j,c in enumerate(centers):
        site[(cell==c).all(axis=1)] = j
    return site


def nearest(lat,lon,centers):
    v = frame(lat,lon)[:,0]
    dot = v @ frame(*centers.T)[:,0].T
    return dot.argmax(axis=1),6371.*np.arccos(np.clip(dot.max(axis=1),-1.,1.))


def stations(centers):
    with STATIONS.open(encoding="utf8") as src:
        rows = list(csv.DictReader(src))
    start = np.array([v["start"] for v in rows])
    end = np.array([v["end"] for v in rows])
    v = frame(*np.array([[float(r["latitude"]),float(r["longitude"])] for r in rows]).T)[:,0]
    km = 6371.*np.arccos(np.clip(frame(*centers.T)[:,0] @ v.T,-1.,1.))
    reach = []
    for year in YEARS:
        day = f"{year}-07-01"
        dist = km[:,(start<=day)&(end>=day)]
        reach.append(np.partition(dist,3,axis=1)[:,3])
    return np.array(reach)


def spectrum(records,site,n):
    era = np.searchsorted(DAYS,records[:,0],side="right")
    magnitudes = records[:,4]
    counts = np.zeros((n,3,3),int)
    np.add.at(counts,(site,era,band(magnitudes)),1)
    table = []
    for j in range(3):
        m = magnitudes[era==j]
        result = obs.completeness(m.tolist())
        low,high,large = counts[:,j].sum(axis=0)
        table.append({"years":int((ERA==j).sum()),"counts":[int(low),int(high),int(large)],
                      "small_per_large":(low+high)/large if large else None,
                      "n_52":int((m>=5.2).sum()),"above_47_below_48":int(((m>4.7)&(m<4.8)).sum()),
                      "mc":result[0] if result else None,"b":result[1] if result else None,
                      "b_error":result[2] if result else None,"b_events":result[3] if result else None})
    return counts,table


def coverage(x,records):
    a = records[(records[:,3]>70.)&(records[:,3]<=150.)]
    site = assigned(a[:,1],a[:,2],x.center)
    use = site>=0
    n = len(x.center)
    counts,table = spectrum(a[use],site[use],n)
    closest,km = nearest(a[:,1],a[:,2],x.center)
    outside = (km>=150.)&(km<=350.)&~use
    region,surround = spectrum(a[outside],x.region[closest[outside]],len(np.unique(x.region)))
    reach = stations(x.center)
    cells = []
    for i,c in enumerate(x.center):
        values = []
        for j in range(3):
            v = a[(site==i)&(np.searchsorted(DAYS,a[:,0],side="right")==j),4]
            result = obs.completeness(v.tolist())
            values.append({"counts":counts[i,j].tolist(),"mc":result[0] if result else None,
                           "fourth_km":float(np.median(reach[ERA==j,i]))})
        cells.append({"center":c.tolist(),"region":int(x.region[i]),"eras":values})
    for j,v in enumerate(table):
        v["fourth_km"] = float(np.median(reach[ERA==j]))
    return {"cells":cells,"inside":table,"surrounding":surround,
            "regional_reference":region.tolist()},counts,region


def retention(counts):
    """Degrade more densely reported bands to the lowest ratio in that area."""
    # Half-event smoothing keeps sparse reference groups well defined.
    ratio = (counts[:,:,:2]+.5)/(counts[:,:,2:]+.5)
    return ratio.min(axis=1,keepdims=True)/ratio
