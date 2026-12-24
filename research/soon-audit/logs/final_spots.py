import json
C='.cache/next/'
for d in ('1','7','30'):
    a=json.load(open(C+f'spots-{d}-2012-1.json')); b=json.load(open(C+f'spots-{d}-2026-1.json'))[:len(a)]
    out=[]
    for x,y in zip(a,b):
        same=len(x)==len(y) and all(p['cell']==q['cell'] and p['issue']==q['issue'] and p['event']==q['event'] for p,q in zip(x,y))
        m=max(abs(p['mass']-q['mass'])/max(p['mass'],1e-300) for p,q in zip(x,y))
        out.append((len(x),same,'%.0e'%m))
    print(d,out)
