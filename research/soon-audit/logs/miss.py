import csv,glob,collections
C='.cache/'
held={r['id'] for r in csv.DictReader(open('data/history.csv'))}|{r['id'] for r in csv.DictReader(open(C+'soon/small.csv'))}
why=collections.Counter()
for f in sorted(glob.glob(C+'sources/comcat_small/*.csv')):
    for r in csv.DictReader(open(f)):
        if r['time'][:4]<'2014' and r['id'] not in held:
            m=float(r['mag']); d=r['depth']
            why['M4.75-4.79' if 4.75<=m<4.8 else 'depth' if (not d or not 0<=float(d)<=700) else 'other', '>=2000' if r['time']>='2000' else '<2000', 'M5+' if m>=5 else '']+=1
            if m>=4.95 and r['time']>='2000': print(r['id'],r['time'],m,d,r['type'],r['status'])
print(why)
# issue and cell of each hit, straight from the csv
import json,math,datetime as D
rows=list(csv.DictReader(open('data/history.csv')))
ep=D.datetime(1970,1,1)
T=[(D.datetime.strptime(r['time'],'%Y-%m-%dT%H:%M:%S.%fZ')-ep).total_seconds()/86400 for r in rows]
for days in (1,7,30):
    sp=json.load(open(C+f'next/spots-{days}-2012-1.json'))
    bad=n=0;seen=set()
    for b,s in enumerate(sp):
        st=(D.datetime(1992+2*b,1,1)-ep).days
        for q in s:
            if q['event'] is None: continue
            i=q['event'];n+=1;t=T[i]
            ok=float(rows[i]['mag'])>=5 and q['issue']==st+math.floor((t-st)/days)*days and i not in seen
            seen.add(i);bad+=not ok
    want=sum(1 for r,t in zip(rows,T) if float(r['mag'])>=5 and '1992'<=r['time'][:4]<'2014')
    print(days,'d: hits',n,'M5+ in the table 1992-2013',want,'wrong time, size or twice',bad)
