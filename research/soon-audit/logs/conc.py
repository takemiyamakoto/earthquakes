import json,math,bisect,csv,datetime as D,sys
sys.path.insert(0,'scratch')
C='.cache/'
src=open('years.py').read().split('for days in')[0]; exec(src)
rows=list(csv.DictReader(open('data/history.csv')))
for days in ('1','7'):
    sp=json.load(open(C+f'next/spots-{days}-2012-1.json'))[4:]
    one=lambda pre,d:[json.load(open(C+f'{d}/{pre}-{days}-{2000+2*i}-{len(s)}-1.json')) for i,s in enumerate(sp)]
    a=level(sp,one('four forests, 26 features-m40 early','soon-small'),float(days)); b=level(sp,one('four forests, 20 features-lean','next'),float(days))
    # by size of the target and by whether the cell was busy
    ev=[(math.log(u/v),float(rows[q['event']]['mag']),q['live'],rows[q['event']]) for s,x,y in zip(sp,a,b) for q,u,v in zip(s,x,y) if q['event'] is not None]
    comp=sum(q['mass']*(u-v) for s,x,y in zip(sp,a,b) for q,u,v in zip(s,x,y) if q['event'] is None)
    n=len(ev); print(days,'d n',n,'sum of ln ratios per event %+.4f'%(sum(e[0] for e in ev)/n),'extra expected per event %+.4f'%(comp/n))
    srt=sorted(e[0] for e in ev); print('   ln ratio quantiles',['%.3f'%srt[int(p*(n-1))] for p in (0,.01,.1,.25,.5,.75,.9,.99,1)],'share of events better',sum(e>0 for e in srt)/n)
    clip=sum(max(-1,min(1,e[0])) for e in ev)/n-comp/n; print('   with every ln ratio held within +-1: %+.4f'%clip)
    for lo,hi in ((5,5.5),(5.5,6),(6,6.5),(6.5,10)):
        k=[e[0] for e in ev if lo<=e[1]<hi]; print('   M%.1f-%.1f n %d mean ln ratio %+.4f'%(lo,hi,len(k),sum(k)/len(k)))
    srt=sorted(ev,key=lambda e:-e[0]); 
    for t in (1,2,3,4,6): k=[e[0] for e in ev if e[0]>t]; print('   ln ratio >',t,'n',len(k),'adds %.4f per event of all'%(sum(k)/n))
    print('   largest gains'); 
    for e in srt[:45]: r=e[3]; print('    %.2f'%e[0],r['id'],r['time'][:19],r['latitude'],r['longitude'],r['depth'],'M'+r['mag'],'live %.1e'%e[2])
