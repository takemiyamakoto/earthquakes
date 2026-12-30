"""Archived vertical broadband coverage at two 127 E regional stations.

Only coverage and channel metadata for 2014–18 enter. Daily availability
does not establish operational monitoring or picks used for a catalog.
"""
import argparse
import csv
from datetime import date, datetime, timedelta, timezone
import hashlib
import json
from pathlib import Path
from urllib.request import urlopen

ROOT = Path(__file__).resolve().parents[1]
CACHE = ROOT/".cache/loading/east-uptime"
STUDY = ROOT/"research/loading"
MANIFEST = STUDY/"east-uptime.json"
FIRST = date(2014,1,1)
STOP = date(2019,1,1)
EPOCH = date(1970,1,1)
KEYS = ("GE.TNTI.--","IU.DAV.00","IU.DAV.10")


def inputs(fetch=False):
    data = {}
    for name,record in json.loads(MANIFEST.read_text())["files"].items():
        path = CACHE/name
        if not path.exists() and fetch:
            with urlopen(record["url"],timeout=45) as response:
                raw = response.read(record["bytes"]+1)
        else:
            raw = path.read_bytes()
        if len(raw)!=record["bytes"] or hashlib.sha256(raw).hexdigest()!=record["sha256"]:
            raise ValueError("availability metadata changed in "+name)
        if not path.exists():
            CACHE.mkdir(parents=True,exist_ok=True)
            path.write_bytes(raw)
        data[name] = raw.decode().splitlines()
    return data


def spans(lines):
    out = []
    for line in lines[1:]:
        net,sta,loc,cha,quality,rate,a,b = line.split()
        if (net,sta,loc,cha,quality)!=("GE","TNTI","--","BHZ","D") or float(rate)!=20.:
            raise ValueError("unexpected GEOFON channel")
        start,end = (datetime.fromisoformat(t.replace("Z","+00:00")) for t in (a,b))
        if end<start:
            raise ValueError("negative coverage")
        # FDSN times are first and last samples. Use half-open intervals.
        out.append((start,end+timedelta(seconds=1./float(rate))))
    return sorted(out)


def fractions(intervals,first=FIRST,stop=STOP):
    origin = datetime.combine(first,datetime.min.time(),tzinfo=timezone.utc)
    end = datetime.combine(stop,datetime.min.time(),tzinfo=timezone.utc)
    result = [0.]*(stop-first).days
    last = origin
    for a,b in sorted(intervals):
        a,b = max(last,a),min(end,b)
        while a<b:
            i = (a-origin).days
            right = min(b,origin+timedelta(days=i+1))
            result[i] += (right-a).total_seconds()/86400.
            a = right
        last = max(last,b)
    return [min(1.,v) for v in result]


def mustang(lines,first=FIRST,stop=STOP):
    rows = csv.reader(lines)
    if next(rows)!=["Percent Availability Metric"] or next(rows)!=["value","target","start","end","lddate"]:
        raise ValueError("unexpected MUSTANG schema")
    values = {key+".BHZ.M":{} for key in KEYS[1:]}
    for val,channel,a,b,_ in rows:
        day = datetime.strptime(a,"%Y/%m/%d %H:%M:%S").date()
        if (not first<=day<stop or not 0.<=float(val)<=100. or channel not in values
                or day in values[channel] or not a.endswith(" 00:00:00") or b!=a[:10]+" 23:59:59"):
            raise ValueError("unexpected MUSTANG day or channel")
        values[channel][day] = float(val)/100.
    if any(len(v)!=(stop-first).days for v in values.values()):
        raise ValueError("missing daily metric")
    return [[v[k] for k in sorted(v)] for v in values.values()]


def daily(data=None):
    data = inputs() if data is None else data
    days = list(range((FIRST-EPOCH).days,(STOP-EPOCH).days))
    return (days,fractions(spans(data["ge-spans.txt"])),*mustang(data["iu-mustang.txt"]))


def epochs(data):
    out = {key:[] for key in KEYS}
    for name in ("ge-channels.txt","iu-channels.txt"):
        for row in data[name][1:]:
            cols = row.split("|")
            key = ".".join([cols[0],cols[1],cols[2] or "--"])
            if len(cols)!=17 or cols[3]!="BHZ" or key not in out:
                raise ValueError("unexpected FDSN channel history")
            a,b = cols[-2:]
            out[key].append(dict(sample_hz=float(cols[14]),sensor=cols[10],gain=float(cols[11]),
                                 starts=a if "2014"<=a<"2019" else None,
                                 ends=b if "2014"<=b<"2019" else None))
    return out


def summarize(values,first):
    def run():
        current = 0
        for v in values:
            current = current+1 if v==0. else 0
            yield current
    return dict(days=len(values),mean=sum(values)/len(values),
                below_99=sum(v<.99 for v in values),empty=values.count(0.),
                longest_empty_days=max(run()),minimum=min(values),
                minimum_date=(first+timedelta(days=values.index(min(values)))).isoformat()
                if min(values)<1. else None)


def compare():
    data = inputs()
    _,*series = daily(data)
    annual = {}
    for y in range(FIRST.year,STOP.year):
        a,b = date(y,1,1),date(y+1,1,1)
        annual[str(y)] = {k:summarize(v[(a-FIRST).days:(b-FIRST).days],a)
                          for k,v in zip(KEYS,series,strict=True)}
    periods = spans(data["ge-spans.txt"])
    gaps = [(b[0]-a[1],a[1],b[0]) for a,b in zip(periods,periods[1:])
            if a[1].year==2016 and b[0]>a[1]]
    duration,start,end = max(gaps)
    events = {}
    # Centroid days and their single small neighbor. Match by date and
    # modeled offset because multiple catalog entries can share a date.
    targets = json.loads((CACHE.parent/"seven.json").read_text())["targets"]
    for case in json.loads((STUDY/"seven-results.json").read_text())["cases"]:
        if not case["date"].startswith("2016"):
            continue
        stamp, = [r["time"] for r in targets if r["date"]==case["date"] and r["slab"]
                  and abs(r["slab"]["offset_km"]-case["slab"]["offset_km"])<1.e-7]
        t = datetime.fromtimestamp(stamp*86400.,tz=timezone.utc)
        m = t-timedelta(hours=case["neighbor"]["hours"])
        i,j = (t.date()-FIRST).days,(m.date()-FIRST).days
        week = t-timedelta(days=7)
        events[case["label"]] = dict(
            centroid_day=case["date"],neighbor_day=m.date().isoformat(),
            tnti_week_gap_s=sum(max(0.,(min(b,t)-max(a,week)).total_seconds()) for _,a,b in gaps),
            tnti_at_centroid=any(a<=t<b for a,b in periods),
            tnti_at_neighbor=any(a<=m<b for a,b in periods),
            days={key:dict(centroid=v[i],neighbor=v[j],prior_seven_min=min(v[i-7:i]))
                  for key,v in zip(KEYS,series,strict=True)})
    return dict(manifest_sha256=hashlib.sha256(MANIFEST.read_bytes()).hexdigest(),
                annual=annual,epochs=epochs(data),cases=events,
                tnti_longest_2016_gap=dict(start=start.isoformat(),end=end.isoformat(),
                                           hours=duration.total_seconds()/3600.))


if __name__=="__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--fetch",action="store_true",help="fetch missing pinned station metadata")
    parser.add_argument("--verify",action="store_true",help="only check the four metadata files")
    args = parser.parse_args()
    inputs(args.fetch)
    if not args.verify:
        print(json.dumps(compare(),indent=2,sort_keys=True,allow_nan=False))
