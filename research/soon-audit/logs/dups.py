import csv,math,datetime as D,bisect,collections
R=6371.
def load(p):
    out=[]
    for r in csv.DictReader(open(p,encoding='utf-8')):
        t=D.datetime.strptime(r['time'],'%Y-%m-%dT%H:%M:%S.%fZ')
        if t.year>=2014: continue
        s=(t-D.datetime(1970,1,1)).total_seconds()
        la,lo=math.radians(float(r['latitude'])),math.radians(float(r['longitude']))
        out.append((s,la,lo,float(r['mag']),r['id'],r.get('mag_type',''),float(r['depth'])))
    return out
def dist(a,b):
    c=math.sin(a[1])*math.sin(b[1])+math.cos(a[1])*math.cos(b[1])*math.cos(a[2]-b[2])
    return R*math.acos(max(-1,min(1,c)))
big=load('data/history.csv'); small=load('.cache/soon/small.csv')
print('big',len(big),'small',len(small))
print('order', all(a[0]<=b[0] for a,b in zip(big,big[1:])), all(a[0]<=b[0] for a,b in zip(small,small[1:])))
print('ids shared',len({b[4] for b in big}&{s[4] for s in small}), 'dup ids small',len(small)-len({s[4] for s in small}))
print('mags small', sorted(collections.Counter(s[3] for s in small).items())[:3], max(s[3] for s in small), 'mags big min', min(b[3] for b in big))
print('odd small mags', collections.Counter(round(s[3],2) for s in small if abs(s[3]*10-round(s[3]*10))>1e-6).most_common(10), sum(1 for s in small if abs(s[3]*10-round(s[3]*10))>1e-6))
ts=[s[0] for s in small]
Y=lambda y:(D.datetime(y,1,1)-D.datetime(1970,1,1)).total_seconds()
def pairs(A,B,tb,dt,km):
    n=[]
    for a in A:
        i=bisect.bisect_left(tb,a[0]-dt); j=bisect.bisect_right(tb,a[0]+dt)
        for b in B[i:j]:
            if b is a: continue
            d=dist(a,b)
            if d<km: n.append((a,b,b[0]-a[0],d))
    return n
for dt,km in [(3,50),(5,100),(10,100),(20,100),(60,100)]:
    p=pairs(big,small,ts,dt,km)
    p5=[x for x in p if x[0][3]>=4.95 and x[0][0]>=Y(2000)]
    print('big-small within',dt,'s',km,'km:',len(p),' of which M5+ since 2000:',len(p5))
# expected by chance: same with small shifted by offsets
for off in (120,300,600,-120,-300):
    sh=[(s[0]+off,)+s[1:] for s in small]; t2=[s[0] for s in sh]
    p=pairs(big,sh,t2,10,100); print('  chance, shift',off,len(p), len([x for x in p if x[0][3]>=4.95 and x[0][0]>=Y(2000)]))
tb=[b[0] for b in big]
p=pairs(big,big,tb,10,100); print('big-big within 10 s 100 km', len(p)//2)
p=pairs(small,small,ts,10,100); print('small-small within 10 s 100 km', len(p)//2)
# across issue boundary
p=pairs(big,small,ts,600,200)
x=[(a,b) for a,b,dt,d in p if a[3]>=4.95 and a[0]>=Y(2000) and b[0]<(a[0]//86400)*86400]
print('M5+ target with a small one within 10 min/200 km before midnight while the target is after:',len(x))
for a,b in x[:20]: print(D.datetime(1970,1,1)+D.timedelta(seconds=a[0]),a[3],a[4],D.datetime(1970,1,1)+D.timedelta(seconds=b[0]),b[3],b[4],round(dist(a,b)))
print('events exactly at midnight', [ (s[4],s[3]) for s in big+small if s[0]%86400==0])
