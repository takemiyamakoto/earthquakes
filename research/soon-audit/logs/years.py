import json,math,random,bisect,sys,csv,datetime as D
C='.cache/'
def level(sp,raw,h):
    it=sorted((x['issue']+h,1. if x['event'] is not None else 0.,0. if x['event'] is not None else x['mass']*y) for s,c in zip(sp,raw) for x,y in zip(s,c))
    t=[i[0] for i in it];R=[0.];E=[0.]
    for i in it: R.append(R[-1]+i[1]);E.append(E[-1]+i[2])
    f={}
    def fac(T):
        if T not in f:
            i,j=bisect.bisect_right(t,T-365+1e-9),bisect.bisect_right(t,T+1e-9); f[T]=(300+R[j]-R[i])/(300+E[j]-E[i])
        return f[T]
    return [[y*fac(x['issue']) for x,y in zip(s,c)] for s,c in zip(sp,raw)]
for days in ('1','7','30'):
    sp=json.load(open(C+f'next/spots-{days}-2012-1.json'))[4:]
    def one(pre,d): return [json.load(open(C+f'{d}/{pre}-{days}-{2000+2*i}-{len(s)}-1.json')) for i,s in enumerate(sp)]
    def twelve(base,d):
        sets=[one(base+x,d) for x in ('',', trees 1000',', trees 2000')]
        return [[sum(v)/3 for v in zip(*w)] for w in zip(*sets)]
    a=level(sp,twelve('four forests, 26 features-m40 early','soon-small'),float(days)); b=level(sp,twelve('four forests, 20 features-lean','soon-small'),float(days))
    Y={};cells={}
    for s,x,y in zip(sp,a,b):
        for q,u,v in zip(s,x,y):
            yr=(D.date(1970,1,1)+D.timedelta(q['issue'])).year
            g=math.log(u/v) if q['event'] is not None else -q['mass']*(u-v); n=q['event'] is not None
            r=Y.setdefault(yr,[0,0]); r[0]+=g;r[1]+=n
    tot=sum(r[0] for r in Y.values())/sum(r[1] for r in Y.values())
    rng=random.Random(1);ys=list(Y.values());bs=sorted((lambda k:sum(r[0] for r in k)/sum(r[1] for r in k))([rng.choice(ys) for _ in ys]) for _ in range(4000))
    print(days,'d twelve forests, 26 v 20: %+.4f'%tot,' whole years resampled [%+.4f, %+.4f]'%(bs[100],bs[3899]),' years ahead',sum(r[0]>0 for r in ys),'of',len(ys))
    print('   ',' '.join('%d %+.3f'%(y,r[0]/r[1]) for y,r in sorted(Y.items())))
    print('    2000-2007 %+.4f  2008-2013 %+.4f'%tuple(sum(Y[y][0] for y in k)/sum(Y[y][1] for y in k) for k in (range(2000,2008),range(2008,2014))))
# magnitudes that fall between the two tables
n=0;m5=0
import glob
held={r['id'] for r in csv.DictReader(open('data/history.csv'))}|{r['id'] for r in csv.DictReader(open(C+'soon/small.csv'))}
for f in sorted(glob.glob(C+'sources/comcat_small/*.csv')):
    for r in csv.DictReader(open(f)):
        if r['time'][:4]<'2014' and r['id'] not in held:
            n+=1; m5+=float(r['mag'])>=4.95
            if n<=5: print('in neither table:',r['id'],r['time'],r['mag'],r['depth'])
print('in neither table',n,'M5+',m5)
