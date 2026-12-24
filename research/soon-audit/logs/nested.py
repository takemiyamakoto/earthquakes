import json,math,glob,os
C='.cache/'
for days in ('1','7'):
    sp=json.load(open(C+f'next/spots-{days}-2012-1.json'))[4:]
    fam=['lean','same','m45','m45 law','m45 gaps','m45 both','m45 stand','lean gaps','m45 map','m45 all','m45 one','m45 map40','m45 best','m40 all','m40 full','m40 best','m45 early','m40 early','m40 bare','m40 only gaps','m40 long','m40 short','m40 mix','m40 decay','m45 map40 mix','m45 map40 decay','m45 long','lean map','lean map40','lean map40 plain','lean map45 plain','lean map40 apart','lean map40 b150','lean map40 b600','lean map40 k1','lean map40 k2','lean map40 k6','lean map40 k2 b150']
    T={}
    for v in fam:
        r=[]
        for i,s in enumerate(sp):
            p=C+f'soon-small/{v}-{days}-{2000+2*i}-{len(s)}-1.json'
            if not os.path.exists(p): r=None;break
            r.append(json.load(open(p))['count'])
        if r: T[v]=r
    base=T['lean']; G={}
    N=[sum(x['event'] is not None for x in s) for s in sp]
    for v,r in T.items():
        G[v]=[sum(math.log(a/b) if x['event'] is not None else -x['mass']*(a-b) for x,a,b in zip(s,p,q)) for s,p,q in zip(sp,r,base)]
    print(days,'d',len(T),'variants')
    tot=lambda v,w:sum(G[v][i] for i in w)/sum(N[i] for i in w)
    pick=[];g=0
    for k in range(1,7):
        b=max(G,key=lambda v:tot(v,range(k))); pick.append(b); g+=G[b][k]
    n=sum(N[1:]); print('  chosen on earlier windows only, scored on the next (2002-2013): %+.4f; m40 early there %+.4f; best in hindsight there %+.4f (%s)'%(g/n,tot('m40 early',range(1,7)),max(tot(v,range(1,7)) for v in G),max(G,key=lambda v:tot(v,range(1,7)))));print('  picks',pick)
    a=max(G,key=lambda v:tot(v,range(4))); print('  best on 2000-2007:',a,'%+.4f'%tot(a,range(4)),' on 2008-2013: %+.4f'%tot(a,range(4,7)),'; m40 early %+.4f %+.4f'%(tot('m40 early',range(4)),tot('m40 early',range(4,7))))
