"""Historical P windows. No resynthesis, gap fill or retuning on detections."""
from collections import defaultdict
import csv
import inspect
import os
from functools import lru_cache
import json
from xml.etree import ElementTree as ET

import numpy as np
import obspy
from obspy.geodetics import locations2degrees
from obspy.taup import TauPyModel

from archive import (CACHE, ROOT, EVENTS, STATIONS, load, selected, wave_key, save, sha,
                     verify_plan, MANIFEST)
from scripts import loading_east_picks as picks

HZ = 20
START = -1120
STOP = 820
PANEL = np.arange(START*HZ,STOP*HZ)/HZ
SAMPLE = np.arange(-60*HZ,12*HZ)/HZ
CONTROL = [-1000,-850,-700,-550,-400,-250,-100]
EARTH = 6371.
SITES = [net+'.'+code for net,stations in STATIONS.items() for code in stations]


def product(label,path):
    """Resolve station membership only. Some historic QuakeML IDs have duplicate times."""
    raw = path.read_bytes()
    xml = ET.fromstring(raw)
    for node in xml.iter():
        node.tag = node.tag.split("}")[-1]
    event, = xml.findall("eventParameters/event")
    if event.get("{http://anss.org/xmlns/catalog/0.1}dataid")!=EVENTS[label]:
        raise ValueError("wrong phase product")
    duplicate = {}
    for tag in ("pick","stationMagnitude"):
        prior = {}
        duplicate[tag] = set()
        for node in event.findall(tag):
            uid = node.get("publicID")
            if uid in prior:
                if picks.station(prior[uid])!=picks.station(node):
                    raise ValueError("ambiguous station in historic phase product")
                event.remove(node)
                duplicate[tag].add(uid)
            else:
                prior[uid] = node
    origin = picks.index(event,"origin")[event.findtext("preferredOriginID")]
    mb, = [mag for mag in event.findall("magnitude") if mag.findtext("type").lower()=="mb"]
    location = picks.location(event,origin)
    sensors = picks.index(event,'pick')
    phases = defaultdict(list)
    for a in origin.findall('arrival'):
        site = picks.station(sensors[a.findtext('pickID')])
        if site.split('.')[1] in [s.split('.')[1] for s in SITES] or float(a.findtext('distance'))<9.:
            phases[site].append([a.findtext('phase'),round(float(a.findtext('distance')),3),
                                 float(a.findtext('timeWeight'))])
    return dict(location=location, body_magnitude=picks.magnitude(event,mb),
                duplicate_identifiers={k:len(v) for k,v in duplicate.items()},
                selected_and_local_arrivals=dict(phases))


def historic_inventory(rows):
    with (ROOT/'data/stations.csv').open() as src:
        inventory = list(csv.DictReader(src))
    out = {}
    for label,row in rows.items():
        t = row['time'][:10]
        active = [st for st in inventory if st['start']<=t<=st['end']]
        rng = np.radians(locations2degrees(float(row['latitude']),float(row['longitude']),
                                          np.array([float(st['latitude']) for st in active]),
                                          np.array([float(st['longitude']) for st in active])))*EARTH
        stations = {st['network']+'.'+st['station']:round(float(d),1)
                    for d,st in zip(rng,active,strict=True) if d<=3500}
        out[label] = dict(n=len(stations),within_3500_km=stations)
    return out


def arrivals(files,rows):
    source = json.loads(picks.MANIFEST.read_bytes())
    out = {}
    for k,row in rows.items():
        if k.islower():
            path = picks.CACHE/(EVENTS[k]+'.xml')
            picks.verified(path.read_bytes(),source[EVENTS[k]])
        else:
            path = files[k+'-picks.xml']
        info = product(k,path)
        out[k] = dict(id=row['id'],utc=row['time'],reported_magnitude=float(row['mag']),
                      magnitude_type=row['magType'],**info)
    if [out[l]['location']['n'] for l in 'abcef']!=[27,23,14,34,46]:
        raise ValueError("small origin station count drift")
    return out


@lru_cache(None)
def model():
    return TauPyModel(model='iasp91')


@lru_cache(None)
def travel(latitude,longitude,depth,lat,lon):
    delta = float(locations2degrees(latitude,longitude,lat,lon))
    times = model().get_travel_times(depth,delta,phase_list=["P","p"])
    if not times:
        raise ValueError("no arrival in travel model")
    return float(min(a.time for a in times)),EARTH*np.radians(delta)


def receiver(row):
    return tuple(float(row[k]) for k in ('latitude','longitude','depth'))


def station_xml(files):
    inventory = obspy.Inventory()
    for net in STATIONS:
        inventory += obspy.read_inventory(str(files[net+'.xml']),format='STATIONXML')
    return inventory


def prepare(stream,inventory,t,site):
    """Choose full-length channel by location ID, never amplitude. Missing stays missing."""
    network,station=site.split('.')
    subset=stream.select(network=network,station=station,channel='BHZ')
    inv=inventory.select(network=network,station=station,channel='BHZ',time=t)
    epochs=[]
    for n in inv:
        for s in n:
            for c in s:
                v=c.response.instrument_sensitivity
                epochs.append(dict(location=c.location_code,hz=c.sample_rate,gain=v.value,
                                   units=v.input_units,start=str(c.start_date),end=str(c.end_date),
                                   instrument=c.sensor.description if c.sensor else None))
    record = dict(epochs=epochs,series=[])
    ordered = sorted(subset,key=lambda a:(a.id,a.stats.starttime))
    for tr in ordered:
        stat=tr.stats
        record['series'].append(dict(seed=tr.id,hz=stat.sampling_rate,
                                     duration=round(stat.npts/stat.sampling_rate,3),
                                     first_s=round(stat.starttime-t,3),last_s=round(stat.endtime-t,3)))
    if not len(subset) or not epochs:
        record['status'] = 'missing samples' if epochs else 'no response epoch'
        return record,None
    for tr in ordered:
        sr=tr.stats.sampling_rate
        if (tr.stats.starttime>t+START-20 or tr.stats.endtime<t+STOP+20 or min(abs(sr-20.),abs(sr-40.))>.01
                or tr.data.min()==tr.data.max()):
            continue
        ch=inv.select(location=tr.stats.location)
        channels=[c for n in ch for s in n for c in s if abs(c.sample_rate-sr)<=.01]
        if len(channels)!=1:
            continue
        channel=channels[0]
        if channel.start_date>tr.stats.starttime or (channel.end_date and channel.end_date<tr.stats.endtime):
            continue
        tr=tr.copy()
        tr.detrend('linear')
        tr.remove_response(inventory=ch,output='VEL',water_level=None,pre_filt=(.3,.6,4.,5.))
        tr.filter("bandpass",freqmin=.8,freqmax=3.,corners=4,zerophase=True)
        times=np.arange(tr.stats.npts)/sr+(tr.stats.starttime-t)
        data = np.interp(PANEL,times,tr.data)*1.e9
        if not np.isfinite(data).all() or not np.any(data):
            continue
        background=data[:1000*HZ].reshape(-1,20*HZ)
        rms=np.sqrt(np.mean(background**2,axis=1))
        if (rms<=0).any():
            continue
        record.update(status='usable',seed=tr.id,lat=channel.latitude,lon=channel.longitude,
                      noise_nm_s_p10_median_p90=np.round(np.percentile(rms,[10,50,90]),5).tolist())
        return record,data
    record['status']='no full uninterrupted trace with an unambiguous response'
    return record,None


def process(files,inventory,label,shift,row):
    t=obspy.UTCDateTime(row['time'])+shift*86400
    stream=obspy.Stream()
    for region in ['ES','GE']:
        path=files.get(wave_key(label,region,shift))
        if path:
            stream+=obspy.read(str(path),format="MSEED")
    number=len(stream)
    stream.merge(method=-1)  # only merge adjacent or identical overlapping samples
    coordinates={}
    traces={}
    details={}
    for site in SITES:
        record,data=prepare(stream,inventory,t,site)
        details[site]=record
        if data is None:
            continue
        coordinates[site]=(record['lat'],record['lon'])
        traces[site]=data
    return dict(label=label,shift=shift,time=t,coordinates=coordinates,traces=traces,
                details=dict(n_streams=number,stations=details))


def detector(waveforms,threshold=3.):
    """Last axis is 72 s of 20 Hz velocity from -60 through just before +12 s."""
    if waveforms.shape[-1]!=len(SAMPLE) or not np.isfinite(waveforms).all():
        raise ValueError("aligned finite detector inputs required")
    power=np.concatenate([np.zeros_like(waveforms[...,:1]),
                          np.cumsum(np.square(waveforms),axis=-1)],axis=-1)
    end=np.arange(48*HZ,72*HZ+1)
    short=(power[...,end]-power[...,end-2*HZ])/(2*HZ)
    long=(power[...,end-4*HZ]-power[...,end-44*HZ])/(40*HZ)
    good=long>0
    ratios=np.divide(short,long,out=np.zeros_like(short),where=good)
    hits=ratios>=threshold**2
    prefix=np.concatenate([np.zeros_like(hits[...,:1],int),np.cumsum(hits,axis=-1)],axis=-1)
    span=8*HZ+1
    active=prefix[...,span:]-prefix[...,:-span]>0
    return active,np.sqrt(np.max(ratios,axis=-1)),np.sqrt(np.max(short,axis=-1))


def coincide(active,indices):
    indices=sorted(set(indices))
    if len(indices)<3:
        return None
    return (active[...,indices,:].sum(axis=-2)>=3).any(axis=-1)


def align(obs,hypo,offset=0):
    sites=sorted(obs['traces'])
    times=[]
    distances=[]
    panel=[]
    for site in sites:
        delay,r=travel(*hypo,*obs['coordinates'][site])
        times.append(delay)
        distances.append(float(np.hypot(r,hypo[2])))
        lo=int(round((delay+offset-60-START)*HZ))
        hi=lo+len(SAMPLE)
        if lo<0 or hi>len(PANEL):
            raise ValueError('arrival alignment outside recorded window')
        panel.append(obs['traces'][site][lo:hi])
    return np.stack(panel),sites,np.array(times),np.array(distances)


def cached(files,inventory,label,shift,row):
    """Purge via a digest of every window, response file, version and preprocessing function."""
    keys=[wave_key(label,reg,shift) for reg in ('ES','GE')]+[n+'.xml' for n in STATIONS]
    raw=[sha(files[k].read_bytes()) if k in files else None for k in keys]
    setup=[label,shift,row,raw,obspy.__version__,np.__version__,HZ,START,STOP,
           inspect.getsource(prepare),inspect.getsource(process)]
    digest=sha(json.dumps(setup,sort_keys=True).encode())
    path=CACHE/(digest+'.npz')
    if path.exists() and os.getenv("DETECTION_REFRESH")!="1":
        with np.load(path,allow_pickle=False) as data:
            out=json.loads(str(data['summary']))
            out['time']=obspy.UTCDateTime(out['time'])
            out['traces']={k:data[k] for k in out['coordinates']}
            return out
    out=process(files,inventory,label,shift,row)
    meta={k:v for k,v in out.items() if k!='traces'}
    meta['time']=str(out['time'])
    np.savez(path,summary=json.dumps(meta,allow_nan=False),**out['traces'])
    return out


def stations(observations):
    # Require available channels on all origins AND corresponding day controls for 'common'.
    sets={k:set(rec['traces']) for k,rec in observations.items()}
    return dict(full=set(SITES),without_local=set(SITES)-{'IU.DAV','GE.TNTI'},
                common=set.intersection(*sets.values()),
                as_1993=sets['93',0]&sets['93',-1],as_1995=sets['95',0]&sets['95',-1])


def score_real(observations,networks,rows):
    from scripts.loading_cluster_comcat import catalog
    catalog_rows=catalog()
    out={}
    calibration=[]
    for (label,shift),obs in observations.items():
        target=receiver(rows[label])
        offsets=CONTROL+([0] if shift else [])
        panel,sites,times,distances=align(obs,target)
        active,ratios,peak=detector(panel)
        nulls=detector(np.stack([align(obs,target,dt)[0] for dt in offsets]))[0]
        # Query known local events only after running the detector.
        expected=np.array([(obs['time'].timestamp+dt)/86400 for dt in offsets])
        coincidences=[]
        for i,t in enumerate(expected):
            lo,hi=np.searchsorted(catalog_rows[:,0],[t-12./86400,t+12./86400])
            events=catalog_rows[lo:hi]
            if len(events):
                dist=EARTH*np.radians(locations2degrees(*target[:2],*events[:,1:3].T))
                if np.any(dist<=200.):
                    coincidences.append(offsets[i])
        decisions={}
        for name,net in networks.items():
            ix=[i for i,s in enumerate(sites) if s in net]
            detections=coincide(nulls,ix)
            decisions[name] = dict(stations=len(ix),event=bool(coincide(active,ix)) if len(ix)>=3 and not shift else None,
                                   controls=len(detections) if detections is not None else 0,
                                   triggered=int(detections.sum()) if detections is not None else None,
                                   triggered_offsets=[dt for dt,flag in zip(offsets,detections,strict=True)
                                                      if flag] if detections is not None else [])
        if label.islower() and shift==0:
            # Subtract pre-onset noise power. Keep weak traces and truncate below zero.
            noise = np.mean(panel[:,:35*HZ]**2,axis=1)
            per_station = np.sqrt(np.maximum(peak**2-noise,0.))*distances/1000
            calibration.append(float(np.median(per_station)*10.**(4.3-float(rows[label]['mag']))))
        out[label+('_control' if shift else '_event')] = dict(utc=str(obs['time']),networks=decisions,control_with_local_M4=coincidences,
                                      alignments={s:dict(first_p_s=round(times[i],3),
                                                         distance_km=round(distances[i],2),
                                                         max_rms_ratio=round(ratios[i],3),
                                                         peak_nm_s=round(peak[i],5))
                                                  for i,s in enumerate(sites)},**obs['details'])
    return out,calibration


def run():
    rows=selected()
    files=load()
    if len(files)!=58:
        raise ValueError('source manifest incomplete')
    # FDSN returned repeated 503s for a combined request. Location 00 was
    # down for CHTO on this control date. Append its second sensor records.
    key=wave_key('C','ES',-1)
    joined=CACHE/'combined-C-control.mseed'
    joined.write_bytes(files[key].read_bytes()+files['C-extra.mseed'].read_bytes())
    files[key]=joined
    inventory=station_xml(files)
    observations={}
    for label,row in rows.items():
        for shift in [0,-1]:
            print(label,shift,flush=True)
            observations[label,shift]=cached(files,inventory,label,shift,row)
    networks=stations(observations)
    real,scale=score_real(observations,networks,rows)
    from injections import inject
    results=inject(observations,networks,rows,scale)
    return dict(plan=verify_plan(),manifest=sha(MANIFEST.read_bytes()),obspy=obspy.__version__,
                station_table=sha((ROOT/'data/stations.csv').read_bytes()),
                configuration={k:sorted(v) for k,v in networks.items()},inventory=historic_inventory(rows),
                phase_products=arrivals(files,rows),waveforms=real,injections=results)



