import sys; sys.argv=['x','1','four forests, 26 features-m40 early','soon-audit']
exec(open('rescore.py').read())
T=[]
for w,(s,x,y) in enumerate(zip(sp,A,G)):
    for q,u,v in zip(s,x,y):
        if q['event'] is None: T.append((abs(q['mass']*(u-v)),2000+2*w,q['mass'],u,v,q['live'],(D.date(1970,1,1)+D.timedelta(q['issue'])).isoformat()))
T.sort(reverse=True); print('controls',len(T),'sum |m(a-b)|',sum(t[0] for t in T),' root of sum of squares %.0f'%math.sqrt(sum(t[0]**2 for t in T)))
for t in T[:12]: print('%.1f window %d mass %.3g new %.3g baseline %.3g live %.3g %s'%t)
