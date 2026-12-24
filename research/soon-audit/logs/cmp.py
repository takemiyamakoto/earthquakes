import json,sys,os,glob
os.chdir('.cache')
A,B=sys.argv[1],sys.argv[2]
for pat in sys.argv[3:]:
    for f in sorted(glob.glob(A+'/'+glob.escape(pat)+'*' if '*' not in pat else A+'/'+pat)):
        n=os.path.basename(f); g=B+'/'+n
        if not os.path.exists(g): print('missing',n); continue
        a,b=json.load(open(f)),json.load(open(g))
        def d(x,y):
            assert len(x)==len(y),(len(x),len(y))
            m=r=0
            for u,v in zip(x,y):
                e=abs(u-v); m=max(m,e); r=max(r,e/max(abs(u),abs(v),1e-300))
            return 'abs %.1e rel %.1e'%(m,r)
        if isinstance(a,dict):
            nf=min(len(a['features'][0]),len(b['features'][0]))
            fa=[max((abs(p[k]-q[k]) for p,q in zip(a['features'],b['features']))) for k in range(nf)]
            print(n,'| x',d(a['x'],b['x']),'| pace',d(a['pace'],b['pace']),'| count',d(a['count'],b['count']),'| features abs %.1e (column %d)'%(max(fa),fa.index(max(fa))))
        elif isinstance(a[0],list) and isinstance(a[0][0],float): print(n,d(a[0],b[0]),[d(x,y) for x,y in zip(a[1],b[1])])
        else: print(n,d(a,b))
