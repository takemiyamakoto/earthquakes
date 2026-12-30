"""Archive deterministic event windows. Network opt-in only."""
import argparse
import csv
from datetime import datetime, timedelta, timezone
import hashlib
import io
import json
from pathlib import Path
import subprocess
import re
import time

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
CACHE = ROOT / ".cache/showcase/v1/detection"
MANIFEST = HERE / "sources.json"
EVENTS = dict(zip(
    ('93', '95', 'A', 'B', 'C', 'E', 'F', 'a', 'b', 'c', 'e', 'f'),
    ('usp00061nd','usp0006vxw','us20005id2','us10006nlv','us20007cya','us6000b48d',
     'us6000exg0','us20005k4q','us10006nzi','us20007dvx','us7000arr4','us6000eyca'), strict=True))
STATIONS = {'IU':['GUMO','TATO','PMG','CHTO','CTAO','DAV','MAJO'], 'II':['WRAB','KAPI','ERM'],'GE':['TNTI']}
ES = "https://service.earthscope.org/fdsnws/"
GFZ = "https://geofon.gfz.de/fdsnws/"


def sha(data):
    return hashlib.sha256(data).hexdigest()


def save(path, data):
    path.write_text(json.dumps(data, indent=2, sort_keys=True, allow_nan=False) + "\n")


def verify_plan():
    key, name = (HERE/"plan.sha256").read_text().split()
    if key != sha((HERE/name).read_bytes()):
        raise ValueError("historical detection plan changed")
    return key


def catalog(quarters):
    book = json.loads((ROOT/'data/sources.json').read_text())
    for year, q in quarters:
        if not (1990 <= year <= 2025 and 1 <= q <= 4):
            raise ValueError("quarter outside historical period")
        source = "comcat_small" if year < 2015 else "comcat_full"
        name = f"m40_{year}q{q}.csv"
        data = (ROOT/'.cache/sources'/source/name).read_bytes()
        if sha(data) != book[source]["files"][name]["sha256"]:
            raise ValueError(f"wrong digest for {name}")
        yield from csv.DictReader(io.StringIO(data.decode()))


def selected():
    quarters = [(1993,4),(1995,2),(2016,2),(2016,3),(2016,4),(2020,3),(2021,3)]
    rows = {r['id']:r for r in catalog(quarters) if r['id'] in EVENTS.values()}
    return {k:rows[v] for k,v in EVENTS.items()}


def wave_key(label,region,shift):
    prefix = "prior-" if label.islower() else "target-"
    return f"{prefix}{label}-{region}{shift}.mseed"


def requests(events):
    yield "C-extra.mseed", ES+("dataselect/1/query?net=IU&sta=CHTO&cha=BHZ&loc=10"
                              "&starttime=2016-10-08T14:26:20&endtime=2016-10-08T15:01:30")
    yield 'dav-history.txt', ES+'station/1/query?sta=DAV&starttime=1993-10-01&endtime=1993-10-10&level=channel&format=text'
    for key,start,end in [('historical','1993-10-01','1993-10-10'),('after','2021-07-19','2021-07-20')]:
        yield key+'.txt', ES+f'station/1/query?starttime={start}&endtime={end}&level=channel&format=text&lat=6&lon=127&maxradius=40&cha=BHZ'
    epochs = [1415321651064,1415321863736,1467068494040,1481079369040,
              1483748447040,1601746343040,1632604102040]
    for (key,uid),epoch in zip(list(EVENTS.items())[:7],epochs,strict=True):
        yield key+'-picks.xml', f'https://earthquake.usgs.gov/product/phase-data/{uid}/us/{epoch}/quakeml.xml'

    for net, stations in STATIONS.items():
        src = GFZ if net == 'GE' else ES
        yield f"{net}.xml", src + 'station/1/query?net=' + net + '&sta=' + ','.join(stations) + (
            '&cha=BHZ&level=response&starttime=1993-09-20&endtime=2021-07-22')
    for shift in (0, -1):
        for label, row in events.items():
            for region in ('ES','GE'):
                if region == 'GE' and label.isnumeric():
                    continue
                t = datetime.fromisoformat(row['time']) + timedelta(days=shift)
                if not 1993 <= t.year <= 2021:
                    raise ValueError("unexpected waveform date")
                fmt = '%Y-%m-%dT%H:%M:%S'
                start = (t-timedelta(minutes=20)).strftime(fmt)
                end = (t+timedelta(minutes=15)).strftime(fmt)
                src = GFZ if region == 'GE' else ES
                names = 'net=GE&sta=TNTI' if region == 'GE' else (
                    'net=IU,II&sta='+','.join(STATIONS['IU']+STATIONS['II']))
                if label=='C' and region=='ES' and shift==-1:
                    names+='&cha=BHZ&loc=00'
                else:
                    names+='&cha=BHZ'
                yield (wave_key(label,region,shift), src + 'dataselect/1/query?' +
                       names + '&starttime='+start+'&endtime='+end)


def retrieve(task):
    key, url = task
    path = CACHE/key
    status = None
    for i in range(3):
        if i:
            time.sleep(5*i)
        out = subprocess.run(["curl", "--silent", "--show-error", "--max-time", "120",
                              "--max-filesize", "25000000", "-w", "%{response_code}",
                              "--output", str(path), url], capture_output=True)
        status = int(out.stdout or 0) if not out.returncode else 0
        if status in (200,204,400,404,501):
            break
    rec = dict(url=url, retrieved_utc=str(datetime.now(timezone.utc).date()), status=status)
    if status == 200:
        data = path.read_bytes()
        rec.update(sha256=sha(data),bytes=len(data))
    else:
        if path.exists():
            print(key, path.read_bytes()[:100],flush=True)
            path.unlink()
    print(key, status, rec.get('bytes',0),flush=True)
    return key,rec


def equivalent_digest(key,data):
    """Handle dynamic response timestamps, record packing and row ordering."""
    if key in {'IU.xml','II.xml','GE.xml'}:
        body,count=re.subn(rb'<Created>[^<]+</Created>',b'<Created/>',data)
        if count!=1:
            raise ValueError('StationXML creation time missing')
        return sha(body)
    if key.endswith('.mseed'):
        import obspy
        st=obspy.read(io.BytesIO(data),format='MSEED')
        st.merge(method=-1)
        rows=sorted((tr.id,tr.stats.starttime.ns,float(tr.stats.sampling_rate),
                     tr.stats.npts,sha(tr.data.astype('<i8').tobytes())) for tr in st)
        return sha(json.dumps(rows).encode())
    if key.endswith(('.csv','.txt')):
        return sha(b'\n'.join(sorted(data.splitlines())))
    return sha(data)


def verify(path, record):
    if record['status'] != 200:
        return False
    data = path.read_bytes()
    if sha(data) != record['sha256'] or len(data) != record['bytes']:
        if record.get("canonical_sha256")!=equivalent_digest(path.name,data):
            raise ValueError("content changed in "+path.name)
        print("Repacked or regenerated archive verified by canonical digest",path.name)
    return True


def load():
    book = json.loads(MANIFEST.read_text())
    if book['plan'] != verify_plan():
        raise ValueError("plan mismatch")
    valid = {}
    for key,url in requests(selected()):
        record = book['files'][key]
        if record['url'] != url:
            raise ValueError("unexpected URL")
        if verify(CACHE/key,record):
            valid[key] = CACHE/key
    return valid


def main():
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument('--fetch',action='store_true',help="fetch missing pinned files")
    opt = ap.parse_args()
    CACHE.mkdir(parents=True,exist_ok=True)
    if opt.fetch:
        book=json.loads(MANIFEST.read_text())['files']
        for key,url in requests(selected()):
            if book[key]['url']!=url:
                raise ValueError("archive request mismatch")
            if not (CACHE/key).exists() and book[key]['status']==200:
                _,record=retrieve((key,url))
                if record['status']!=200:
                    raise ValueError('archive unavailable for '+key)
    print(len(load()),'pinned files verified')


if __name__=='__main__':
    main()
