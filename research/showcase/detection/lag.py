"""Separate post-inspection fill for an unsupported lag bin in the main study."""
import argparse
from datetime import datetime,timedelta
import json
import time
import numpy as np

from archive import (CACHE, HERE, ES, GFZ, STATIONS, selected, retrieve, verify,
                     load, verify_plan, save, sha, wave_key)
from waveforms import station_xml,cached,align,CONTROL
from injections import blind,observed,summarize,LEVELS
from labels import colocated_lag, m

PLAN=HERE/'lag-plan.md'
MANIFEST=HERE/'lag-sources.json'


def requests(rows):
    for label,row in rows.items():
        if float(row['mag'])<5.5:
            continue
        if label not in {'95','A','C'}:
            raise ValueError('unexpected added anchor')
        t=datetime.fromisoformat(row['time'])+timedelta(days=3)
        begin=(t-timedelta(minutes=20)).strftime('%Y-%m-%dT%H:%M:%S')
        end=(t+timedelta(minutes=15)).strftime('%Y-%m-%dT%H:%M:%S')
        for region,domain in [('ES',ES),('GE',GFZ)]:
            if region=='GE' and label=='95':
                continue
            names='net=GE&sta=TNTI' if region=='GE' else (
                'net=II,IU&sta='+','.join(STATIONS['II']+STATIONS['IU']))
            yield wave_key(label,region,3),domain+'dataselect/1/query?'+names+'&cha=BHZ&starttime='+begin+'&endtime='+end


def inputs(rows,fetch):
    digest=sha(PLAN.read_bytes())
    if digest!=(HERE/'lag-plan.sha256').read_text().split()[0]:
        raise ValueError('supplement plan changed')
    files=load()
    book=json.loads(MANIFEST.read_text())
    if book['plan']!=digest:
        raise ValueError("supplement plan mismatch")
    for key,url in requests(rows):
        path=CACHE/key
        record=book['files'][key]
        if record['url']!=url:
            raise ValueError("unexpected supplemental URL")
        if fetch and not path.exists():
            for attempt in range(3):
                _,actual=retrieve((key,url))
                if actual['status']==200:
                    break
                time.sleep(15)
        if verify(path,record):
            files[key]=path
    if len(files)!=63:
        raise ValueError('supplement windows incomplete')
    return files


def run(fetch):
    rows=selected()
    files=inputs(rows,fetch)
    inv=station_xml(files)
    main=json.loads((HERE/'results/waveforms.json').read_text())
    scale=main['injections']['median_nm_s']
    networks=main['configuration']
    decisions=[]
    queries=[]
    info=[]
    coverage={}
    rng=np.random.default_rng(914120)
    for label in ('95','A','C'):
        row=rows[label]
        obs=cached(files,inv,label,3,row)
        coverage[label]=obs['details']
        if len(obs['traces'])<3:
            continue
        for lat,depth in ((2,80),(2,130),(6,80),(6,130)):
            panel=[]
            for dt in CONTROL+[0]:
                data,sites,_,distance=align(obs,(lat,127.,depth),dt)
                panel.append(data)
                t=(obs['time'].timestamp+dt)/86400.
                clock=(24.*(t%1.)+127./15.)%24.
                info.append((label,'early' if label=='95' else 'late',lat,depth,'day' if 6<=clock<18 else 'night'))
                queries.append([t,lat,127.,depth])
            trials,key=blind(np.stack(panel),distance,scale,rng)
            result=observed(trials,sites,networks)
            decisions.extend(result[key].reshape(len(panel),len(LEVELS),len(networks)))
    lag=colocated_lag(m.com.catalog(),np.asarray(queries))
    labels=[(*g,'day1' if t<=1 else 'days2_7' if t<=7 else 'later','after')
            for g,t in zip(info,lag,strict=True)]
    summary=summarize(decisions,labels,networks)
    return dict(original_plan=verify_plan(),plan=sha(PLAN.read_bytes()),seed=914120,
                archive=sha(MANIFEST.read_bytes()),levels_factor_magnitude=LEVELS,
                scale_nm_s=scale,coverage=coverage,lag=summary['lag_days2_7'],
                day1=summary['lag_day1'],later=summary['lag_later'])


if __name__=='__main__':
    ap=argparse.ArgumentParser(description=__doc__)
    ap.add_argument('--fetch',action='store_true')
    save(CACHE/'lag.json',run(ap.parse_args().fetch))
