"""Discovery only. Keep the 23 low slots. Separate pair rank by total degree."""
from collections import Counter
from itertools import combinations_with_replacement
from pathlib import Path
from random import Random
import sys
import numpy as np

sys.path.insert(0,'../s4_widepair_20261213')
from search import B,layer,add,cases,values
from mixed import encode,rank

def candidate(k, seed):
    rng=Random(seed)
    low=[x for x in B if sum(x)<=2 or x==(1,1,1) or sum(x) in (3,4) and max(x)>=3]
    pool=sorted(set(add(x,y) for x,y in combinations_with_replacement(low,2)))
    p=[{x:1} for x in low]
    for d,n in [(5,4),(6,5),(7,8),(8,17)]:
        available=[x for x in pool if sum(x)==d]
        for _ in range(n):
            p.append({e:rng.randrange(1,13) for e in rng.sample(available,k)})
    return p

def screen(p):
    groups=[[] for _ in range(17)]
    for x,y in combinations_with_replacement(p,2):
        groups[sum(next(iter(x)))+sum(next(iter(y)))].append((x,y))
    for d in reversed(range(17)):
        pos={x:i for i,x in enumerate(layer(d))}
        a=np.zeros((len(groups[d]),len(pos)),dtype=np.int32)
        for i,(x,y) in enumerate(groups[d]):
            for e,c in x.items():
                for f,b in y.items():
                    a[i,pos[add(e,f)]]+=c*b
        h=rank(a%13)
        if h!=len(pos):return 'layer',d,len(pos)-h
    mat=np.array([[q.get(x,0) for x in B] for q in p],dtype=np.int32)
    for mask,t,n in cases():
        h=rank(mat@np.array(values(mask,t),dtype=np.int32)%13)
        if h!=n:return 'eval',t,n-h
    return 'success',0,0

if __name__=='__main__':
    for k in (6,8,12,16):
        count=Counter()
        for seed in range(80):
            p=candidate(k,seed)
            result=screen(p)
            count[result]+=1
            if result[0]=='success':
                print(k,seed,result,flush=True)
                with Path(sys.argv[1]).open('x') as f:
                    f.write(encode(p)+'\n')
                sys.exit()
        print(k,count.most_common(6),flush=True)
    sys.exit(1)
