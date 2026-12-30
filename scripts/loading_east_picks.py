"""Audit eight pinned USGS phase products. Offline unless --fetch is supplied."""
import argparse
from collections import Counter
import hashlib
import json
from math import isfinite, radians
from pathlib import Path
import re
import subprocess
from xml.etree import ElementTree as ET

ROOT = Path(__file__).resolve().parents[1]
MANIFEST = ROOT/"research/loading/east-picks.json"
CACHE = ROOT/".cache/loading/east-picks"
IDS = ("usp0006b60","usb000s4ze","us20005k4q","us10006nzi","us20007dvx",
       "us7000arr4","us6000eyca","us7000qrb0")
CASES = dict(zip(IDS,(None,None,"A","B","C","E","F",None),strict=True))
FOCUS = ("GE.TNTI","IU.DAV")


def verified(data,record):
    if len(data)!=record["bytes"] or hashlib.sha256(data).hexdigest()!=record["sha256"]:
        raise ValueError("phase product digest or size changed")
    return data


def read(uid,record,fetch):
    url = record["url"]
    if uid not in IDS or not re.fullmatch(
            r"https://earthquake\.usgs\.gov/product/phase-data/"+uid+r"/us/\d+/quakeml\.xml",url):
        raise ValueError("unexpected historical phase product")
    path = CACHE/(uid+".xml")
    if fetch and not path.exists():
        command = ["curl","--fail","--silent","--show-error","--retry","2","--max-time","45",url]
        data = verified(subprocess.check_output(command),record)
        path.parent.mkdir(parents=True,exist_ok=True)
        path.write_bytes(data)
    return verified(path.read_bytes(),record)


def index(event,tag):
    rows = event.findall(tag)
    lookup = {r.attrib["publicID"]:r for r in rows}
    if len(lookup)!=len(rows):
        raise ValueError("duplicate "+tag+" reference")
    return lookup


def number(row,key):
    value = float(row.findtext(key))
    if not isfinite(value):
        raise ValueError("nonfinite field "+key)
    return value


def station(row):
    sensor = row.find("waveformID")
    return sensor.attrib["networkCode"]+"."+sensor.attrib["stationCode"]


def networks(sites):
    return dict(sorted(Counter(s.split(".")[0] for s in sites).items()))


def geometry(sites):
    """Gap of the *remaining* positive-time-weight stations at a fixed origin."""
    if not sites:
        return dict(n=0,nearest=None,nearest_km=None,gap_deg=None)
    azimuths = sorted(a for _,a in sites.values())
    after = azimuths[1:]+[azimuths[0]+360]
    nearest = min(sites,key=sites.get)
    return dict(n=len(sites),nearest=nearest,nearest_km=sites[nearest][0],
                gap_deg=max(b-a for a,b in zip(azimuths,after,strict=True)))


def location(event,origin):
    picks = index(event,"pick")
    sites = {}
    phases = Counter()
    arrivals = origin.findall("arrival")
    for a in arrivals:
        if number(a,"timeWeight")<=0.:
            continue
        site = station(picks[a.findtext("pickID")])
        km = 6371.*radians(number(a,"distance"))
        az = number(a,"azimuth")
        if not 0.<=az<=360. or km<0.:
            raise ValueError("invalid arrival geometry")
        if site in sites and (km,az)!=sites[site]:
            raise ValueError("inconsistent geometry at "+site)
        sites[site] = km,az
        phases[site] += 1
    without = {s:v for s,v in sites.items() if s not in FOCUS}
    return dict(arrivals=len(arrivals),positive=sum(phases.values()),**geometry(sites),
                networks=networks(sites),without_focus=geometry(without),
                within_1000_km={s:km for s,(km,_) in sorted(sites.items()) if km<=1000.},
                focus_arrivals={s:phases[s] for s in FOCUS})


def magnitude(event,mag):
    """Resolve direct waveform references and references via an amplitude."""
    amplitudes = index(event,"amplitude")
    stations = index(event,"stationMagnitude")
    listed,positive = set(),set()
    counts = Counter()
    for c in mag.findall("stationMagnitudeContribution"):
        row = stations[c.findtext("stationMagnitudeID")]
        if row.find("waveformID") is None:
            row = amplitudes[row.findtext("amplitudeID")]
        site = station(row)
        listed.add(site)
        if not c.findtext("weight"):
            counts["missing"] += 1
        elif number(c,"weight")>0.:
            counts["positive"] += 1
            positive.add(site)
        else:
            counts["nonpositive"] += 1
    return dict(kind=mag.findtext("type"),value=number(mag,"mag/value"),
                reported=int(mag.findtext("stationCount")),entries=sum(counts.values()),
                positive_entries=counts["positive"],missing_weights=counts["missing"],
                listed=len(listed),positive=len(positive),networks=networks(positive),
                focus_listed=sorted(listed.intersection(FOCUS)),
                focus_positive=sorted(positive.intersection(FOCUS)))


def parse(data,uid):
    root = ET.fromstring(data)
    for el in root.iter():
        el.tag = el.tag.split("}")[-1]
    event, = root.findall("./eventParameters/event")
    if event.get("{http://anss.org/xmlns/catalog/0.1}dataid")!=uid:
        raise ValueError("wrong earthquake in phase product")
    origin = index(event,"origin")[event.findtext("preferredOriginID")]
    mag = index(event,"magnitude")[event.findtext("preferredMagnitudeID")]
    day = origin.findtext("time/value")[:10]
    if not "1990-01-01"<=day<"2026-01-01":
        raise ValueError("unexpected origin date")
    return dict(id=uid,case=CASES[uid],origin_day=day,
                location=location(event,origin),magnitude=magnitude(event,mag))


def compare(fetch=False):
    book = json.loads(MANIFEST.read_bytes())
    if set(book)!=set(IDS):
        raise ValueError("expected the eight archived products")
    rows = [parse(read(uid,book[uid],fetch),uid) for uid in IDS]
    return dict(manifest_sha256=hashlib.sha256(MANIFEST.read_bytes()).hexdigest(),events=rows)


if __name__=="__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--fetch",action="store_true",help="download missing pinned products")
    print(json.dumps(compare(parser.parse_args().fetch),indent=2,sort_keys=True,allow_nan=False))
