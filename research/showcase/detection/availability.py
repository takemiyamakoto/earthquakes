"""Coverage on every UTC date touched by the seven target weeks."""
import argparse
import csv
from datetime import date, timedelta
import json

from archive import (HERE, CACHE, GFZ, STATIONS, selected, retrieve, verify, verify_plan,
                     save, sha)
from scripts import loading_east_uptime as uptime

MANIFEST = HERE/'availability.json'
METRICS = 'https://service.earthscope.org/mustang/measurements/1/query?metric=percent_availability&target='
SITES = [net+'.'+name for net,stations in STATIONS.items() if net!='GE' for name in stations]


def windows():
    for label,row in selected().items():
        if not label.islower():
            last=date.fromisoformat(row['time'][:10])
            yield label,last-timedelta(days=7),last


def requests():
    for key,start,end in windows():
        suffix=f'&start={start}&end={end}T23:59:59'
        names=','.join(site+'.*.BHZ.*' for site in SITES)
        yield key+'-availability.csv',METRICS+names+suffix+'&format=text'
        if not key.isnumeric():
            yield key+'-availability.txt',GFZ+'availability/1/query?net=GE&sta=TNTI&cha=BHZ'+suffix+'.999999&format=text'


def read(fetch=False):
    book=json.loads(MANIFEST.read_text())['files']
    output={}
    for key,url in requests():
        path=CACHE/key
        if book[key]['url']!=url:
            raise ValueError("unexpected coverage URL")
        if fetch and not path.exists():
            retrieve((key,url))
        if not verify(path,book[key]):
            raise ValueError('missing coverage metadata for '+key)
        output[key]=path.read_text().splitlines()
    return output


def parse(lines,start):
    data=csv.reader(lines)
    if next(data)!=['Percent Availability Metric'] or next(data)!=['value','target','start','end','lddate']:
        raise ValueError("unexpected MUSTANG schema")
    coverage={}
    for val,key,first,last,_ in data:
        day=(date.fromisoformat(first[:10].replace('/','-'))-start).days
        net,station,loc,channel,quality=key.split('.')
        if (net+'.'+station not in SITES or channel!='BHZ' or quality!='M'
                or not 0<=day<8 or not 0<=float(val)<=100. or not first.endswith(" 00:00:00")
                or last!=first[:10]+" 23:59:59"):
            raise ValueError("unexpected daily coverage")
        entry=coverage.setdefault(key,[None]*8)
        if entry[day] is not None:
            raise ValueError("duplicate coverage")
        entry[day]=float(val)/100.
    return coverage


def run(fetch=False):
    data=read(fetch)
    rows={}
    for label,start,end in windows():
        coverage=parse(data[label+'-availability.csv'],start)
        if label+'-availability.txt' in data:
            segments=uptime.spans(data[label+'-availability.txt'])
            coverage['GE.TNTI..BHZ.D']=uptime.fractions(segments,start,end+timedelta(days=1))
        def days(site):
            selected=[v for k,v in coverage.items() if k.startswith(site+'.')]
            return [max((v[d] for v in selected if v[d] is not None),default=None) for d in range(8)]
        sites={k:days(k) for k in SITES+['GE.TNTI']}
        eligible=[sum(v[i] is not None and v[i]>=.99 for v in sites.values()) for i in range(8)]
        rows[label]=dict(first=str(start),last=str(end),by_channel=coverage,
                         daily_stations_ge99=eligible,
                         all_dates_ge99=[s for s,v in sites.items() if None not in v and min(v)>=.99],
                         unreported=[s for s,v in sites.items() if all(t is None for t in v)])
    return dict(plan=verify_plan(),manifest=sha(MANIFEST.read_bytes()),weeks=rows)


if __name__=='__main__':
    ap=argparse.ArgumentParser(description=__doc__)
    ap.add_argument('--fetch',action='store_true')
    save(CACHE/'coverage.json',run(ap.parse_args().fetch))
