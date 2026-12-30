"""Fail on changed identities, support, outcomes or non-negligible roundoff."""
import json
from math import isclose

from archive import CACHE,HERE,verify_plan,sha


def compare(x,y,path):
    if isinstance(x,dict):
        if not isinstance(y,dict) or x.keys()!=y.keys():
            raise ValueError("object mismatch at "+path)
        for k,v in x.items():
            compare(v,y[k],path+'/'+k)
    elif isinstance(x,list):
        for i,(a,b) in enumerate(zip(x,y,strict=True)):
            compare(a,b,path+'/'+str(i))
    elif isinstance(x,float):
        if not isclose(x,y,rel_tol=1e-7,abs_tol=1e-8):
            raise ValueError("value mismatch at "+path)
    elif type(x)!=type(y) or x!=y:
        raise ValueError("replay mismatch at "+path)


def main():
    for filename in ['coverage.json','labels.json','waveforms.json','lag.json']:
        actual=json.loads((CACHE/filename).read_bytes())
        expected=json.loads((HERE/'results'/filename).read_bytes())
        if filename=='lag.json':
            if actual['original_plan']!=verify_plan() or actual['plan']!=sha((HERE/'lag-plan.md').read_bytes()):
                raise ValueError('supplemental plan changed')
        elif actual['plan']!=verify_plan():
            raise ValueError("analysis plan changed")
        compare(expected, actual, filename)
        print(filename,"verified")


if __name__=='__main__':
    main()
