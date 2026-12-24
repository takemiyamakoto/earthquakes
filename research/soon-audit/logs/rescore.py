# Independent scoring: level correction and gain from the kept counts, no code shared with the crate.
import json,sys,bisect,csv,datetime as D,random,math,glob,os
C='.cache/'
days=sys.argv[1]; new=sys.argv[2]; where=sys.argv[3] if len(sys.argv)>3 else 'soon-audit'
sp=json.load(open(C+f'next/spots-{days}-2012-1.json'))[4:]
def load(pre,d): return [json.load(open(C+f'{d}/{pre}-{days}-{2000+2*i}-{len(s)}-1.json')) for i,s in enumerate(sp)]
goal=load('four forests, 20 features-lean','next'); a=load(new,where)
h=float(days)
def level(raw,prior=300,past=365):
    it=[]
    for s,c in zip(sp,raw):
        for x,y in zip(s,c): it.append((x['issue']+h,1. if x['event'] is not None else 0.,x['mass']*y if x['event'] is None else 0.))
    it.sort(); t=[i[0] for i in it]; R=[0.];E=[0.]
    for i in it: R.append(R[-1]+i[1]); E.append(E[-1]+i[2])
    f={}
    def fac(T):
        if T not in f:
            i,j=bisect.bisect_right(t,T-past+1e-9),bisect.bisect_right(t,T+1e-9); f[T]=(prior+R[j]-R[i])/(prior+E[j]-E[i])
        return f[T]
    return [[y*fac(x['issue']) for x,y in zip(s,c)] for s,c in zip(sp,raw)],f
def gain(a,b):
    g=n=0
    out=[]
    for s,x,y in zip(sp,a,b):
        gi=ni=0
        for q,u,v in zip(s,x,y):
            if q['event'] is not None: gi+=math.log(u/v); ni+=1
            else: gi-=q['mass']*(u-v)
        out.append(gi/ni); g+=gi;n+=ni
    return n,g/n,out
A,fa=level(a); G,fg=level(goal)
print(new,days,'d: without level %d %+.4f'%gain(a,goal)[:2],' with level %d %+.4f'%gain(A,G)[:2],' '.join('%+.4f'%v for v in gain(A,G)[2]))
print('  level factor range new %.3f..%.3f  baseline %.3f..%.3f'%(min(fa.values()),max(fa.values()),min(fg.values()),max(fg.values())))
