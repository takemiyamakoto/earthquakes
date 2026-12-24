import csv,math,os,sys,bisect
from datetime import datetime as D
os.chdir('.')
def load(p,least):
    o=[]
    for r in csv.DictReader(open(p,encoding='utf-8')):
        y=int(r['time'][:4])
        if y>=2014 or float(r['mag'])<least: continue
        t=(D.strptime(r['time'],'%Y-%m-%dT%H:%M:%S.%fZ')-D(1970,1,1)).total_seconds()/86400
        la,lo=math.radians(float(r['latitude'])),math.radians(float(r['longitude']))
        o.append((t,math.cos(la)*math.cos(lo),math.cos(la)*math.sin(lo),math.sin(la),float(r['mag'])))
    return o
def day(y): return (D(y,1,1)-D(1970,1,1)).days
Phi=lambda z:0.5*math.erfc(-z/math.sqrt(2))
def share(floor,mu,w,th):
    d=(mu-floor)/w; z=th*w
    if d<-6: return 1.
    return Phi(-d)+math.exp(-th*(mu-floor)+z*z/2)*Phi(d-z)
def nm(f,x,step,it=600):
    n=len(x); s=[list(x)]+[[x[j]+(step[j] if j==i else 0) for j in range(n)] for i in range(n)]
    v=[f(p) for p in s]
    for _ in range(it):
        o=sorted(range(n+1),key=lambda i:v[i]); s=[s[i] for i in o]; v=[v[i] for i in o]
        if v[-1]-v[0]<1e-3: break
        c=[sum(p[j] for p in s[:-1])/n for j in range(n)]
        r=[2*c[j]-s[-1][j] for j in range(n)]; fr=f(r)
        if fr<v[0]:
            e=[3*c[j]-2*s[-1][j] for j in range(n)]; fe=f(e)
            s[-1],v[-1]=(e,fe) if fe<fr else (r,fr)
        elif fr<v[-2]: s[-1],v[-1]=r,fr
        else:
            k=[(c[j]+s[-1][j])/2 for j in range(n)]; fk=f(k)
            if fk<v[-1]: s[-1],v[-1]=k,fk
            else:
                s=[s[0]]+[[(p[j]+s[0][j])/2 for j in range(n)] for p in s[1:]]; v=[v[0]]+[f(p) for p in s[1:]]
    i=min(range(n+1),key=lambda i:v[i]); return s[i],v[i]
def rows(floor,y0,y1):
    a=sorted(load('data/history.csv',4.45)+load('.cache/soon/small.csv',floor)); t=[e[0] for e in a]; R={}
    for i,e in enumerate(a):
        if e[4]<6: continue
        z=30+2*10**(0.5*e[4]-1.8); cz=math.cos(z/6371)
        for j in range(bisect.bisect_right(t,e[0]),bisect.bisect_left(t,e[0]+20)):
            b=a[j]
            if e[1]*b[1]+e[2]*b[2]+e[3]*b[3]>cz: R.setdefault(j,[]).append((e[4],math.log10(max(t[j]-e[0],1e-5))))
    return [(a[j][4],v) for j,v in R.items() if day(y0)<=t[j]<day(y1)]
def run(floor,y0,y1,starts):
    d=rows(floor,y0,y1); print('floor',floor,y0,y1-1,'n',len(d),flush=True)
    def nll(p):
        size,a0,b,w,th=p
        if w<=0.02 or th<=0.1 or w>2: return 1e9
        s=0
        for m,v in d:
            mu=max(size*M-a0-b*l for M,l in v)
            s-= -th*(m-floor)+math.log(th)+math.log(max(Phi((m-mu)/w),1e-300))-math.log(share(floor,mu,w,th))
        return s
    n=len(d); S=sum(m-floor for m,_ in d); n0=-(n*math.log(n/S)-n)
    for name,p in (('EARLY',(0.5,1.05,1.19,.35,2.2)),('WHOLE',(0.7,2.22,1.06,.36,2.46))): print('   ',name,'beats no gap by',round(n0-nll(p),1),flush=True)
    for s in starts:
        p,v=nm(nll,s,(.1,.3,.1,.05,.1)); print('    best size %.2f a %.2f b %.2f width %.2f thin %.2f'%tuple(p),'beats no gap by',round(n0-v,1),flush=True)
run(4.45,1992,2000,[(.7,2.2,1.06,.35,2.3),(.4,.5,1.2,.35,2.2),(.5,1.05,1.19,.35,2.2)])
a=load('data/history.csv',4.45)+load('.cache/soon/small.csv',3.95)
for y0,y1 in ((1995,2000),(1992,2012)):
    mm=[e[4] for e in a if day(y0)<=e[0]<day(y1)]
    from collections import Counter; c=Counter(mm)
    for w,th in ((.35,2.2),(.36,2.46)):
        f=lambda mu:-sum(k*(-th*(m-3.95)+math.log(th)+math.log(Phi((m-mu)/w))-math.log(share(3.95,mu,w,th))) for m,k in c.items())
        g=[3.6+.01*i for i in range(120)]; print('usual',y0,y1-1,'width',w,'thin',th,'n',len(mm),'->',round(min(g,key=f),2))
