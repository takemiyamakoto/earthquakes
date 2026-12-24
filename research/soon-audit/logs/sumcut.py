import re,sys
for f in sys.argv[1:]:
    M={};n=0;issue=None;nz=[]
    for l in open(f):
        m=re.match(r'(\d{4}-\d\d-\d\d), ',l)
        if m: issue=m.group(1); n+=1
        m=re.match(r'    (.{34}) +(\d+) +(\S+e\S+) +(\S+e\S+) +(\d+)$',l)
        if m:
            k=m.group(1).strip(); a,r=float(m.group(3)),float(m.group(4)); c=int(m.group(5))
            o=M.setdefault(k,[0,0,0]); o[0]=max(o[0],a);o[1]=max(o[1],r);o[2]+=c
            if a or r: nz.append((issue,k,a,r))
        if 'control' in l: print(issue,l.strip()[len('control: without the '):][:200])
    print(f.split('/')[-1],'issues',n,'stages',len(M),'stages with any difference',sum(1 for v in M.values() if v[0]))
    for k,v in M.items():
        if v[0]: print('   %-30s abs %.1e rel %.1e  >1e-6: %d'%(k,*v))
    print('   non-zero at',sorted({x[0] for x in nz}))
