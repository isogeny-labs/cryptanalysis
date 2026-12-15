"""Reduce coefficient support by moving in the kernel on selected unions."""
from pathlib import Path
import sys
sys.path.insert(0,str(Path('../multiset_balance_20261214').resolve()))
import synthesize
from color import columns,Space
from collections import defaultdict
import json
import random

SCALES=[bytes(a*x%13 for x in range(256)) for a in range(13)]
REDUCE=SCALES[1]


def add(v,w,k):
    return (int.from_bytes(v,'little')+int.from_bytes(w.translate(SCALES[k%13]),'little')).to_bytes(len(v),'little').translate(REDUCE)


def optimize(coeff,kernel,seed,steps):
    # Keep the kernel systematic on a moving set of zero coefficients.
    rng=random.Random(seed)
    current=best=coeff
    best_count=weight=len(coeff)-coeff.count(0)
    directions=list(kernel)
    for it in range(steps):
        i=rng.randrange(len(directions))
        v=directions[i]
        options=[add(current,v,k) for k in range(1,13)]
        cand=max(options,key=lambda row:row.count(0))
        new=len(cand)-cand.count(0)
        if new<=weight or (new-weight<=3 and rng.randrange(5)==0):
            current,weight=cand,new
            if new<best_count:
                best_count,best=new,current
        # Swap the free coordinate with another current zero.
        eligible=[j for j,x in enumerate(v) if x and not current[j]]
        if not eligible:continue
        p=rng.choice(eligible)
        v=v.translate(SCALES[pow(v[p],-1,13)])
        for j,u in enumerate(directions):
            if u[p] and j!=i:
                directions[j]=add(u,v,-u[p])
        directions[i]=v
    return list(best.rstrip(b'\0'))


def main(dest,rows,k,steps,seeds):
    synthesize.main(dest,rows,k)
    path=dest/'scaled.json'
    data=json.loads(path.read_text())
    groups=defaultdict(set)
    for f in data['fibers']:
        for j in f['picks']:
            groups[j].update(map(tuple,f['decode']))
    kernels={}
    for j,row in enumerate(data['forms'],1):
        n=220 if j<=k else 286
        sites=tuple(sorted(groups[j]))
        if (sites,n) not in kernels:
            space=Space()
            ker=[]
            for i,v in enumerate(columns(sites)):
                if i==n:break
                rel=space.insert(bytes(i)+b'\1'+bytes(n-i-1)+v,n)
                if rel is not None:ker.append(rel)
            kernels[sites,n]=ker
        data['forms'][j-1]=optimize(bytes(row).ljust(n,b'\0'),kernels[sites,n],j+57*seeds[j-1],steps)
    path.write_text(json.dumps(data,separators=(',',':'))+'\n')
    print('terms',sum(len(v)-v.count(0) for v in data['forms']))


if __name__=='__main__':
    seeds=([int(sys.argv[5])]*57 if sys.argv[5].isdigit() else
           list(map(int,Path(sys.argv[5]).read_text().split())))
    assert len(seeds)==57
    main(Path(sys.argv[1]),Path(sys.argv[2]),int(sys.argv[3]),int(sys.argv[4]),seeds)
