"""Check rounded prices independently of the optimizer."""
from pathlib import Path
from functools import lru_cache
import sys
import subprocess

L=7475
scale=1000000
def bits(s):
    return [1<<j for j in range(13) if s>>j&1]

def check(m,prices,K):
    weight={}
    for line in prices.read_text().splitlines():
        a,b,c=line.split()
        key=(a if a in ('fee','miss','gamma','unit') else int(a),int(b))
        assert key not in weight
        weight[key]=int(c)
    unit=weight.pop(('unit',0),scale)
    assert unit>0 and all(abs(v)<=10**9 for v in weight.values())
    gamma=weight.pop(('gamma',0),0)
    fee=weight.pop(('fee',0))
    missed={b:weight.pop(('miss',b),0) for b in bits(8191)}
    assert all(0<=p<len(m) and b in bits(m[p]) and v>=0 for (p,b),v in weight.items())
    counts={b:sum(bool(r&b) for r in m) for b in missed}
    assert sum(58-counts[b] for b in bits(L))==18
    total=57*fee+K*gamma+sum(weight.values())+sum((58-counts[b])*v for b,v in missed.items())
    print('budget',total,flush=True)
    @lru_cache(None)
    def cost(p,s):
        return sum(weight.get((p,b),0) for b in bits(s&m[p]))
    @lru_cache(None)
    def base(s):
        return fee+sum(missed[b] for b in bits(8191^s))
    @lru_cache(None)
    def cheapest(s,left,heavy):
        if not left:return 10**15 if heavy else 0
        least=10**15
        for p,r in enumerate(m):
            hit=r&s
            if not hit&(left&-left) or hit&~left:continue
            met=(r&heavy).bit_count()>=2 and hit&heavy
            least=min(least,cost(p,s)+cheapest(s,left^hit,0 if met else heavy))
        return least
    assert all(not (r&4331 and r&3860) for r in m)
    for s in range(8192):
        h=8-(s&L).bit_count()
        if h==0 and s&516 and s&200:continue
        if K==2 and h:continue
        if K==3 and h>=3:continue
        a,b=s&4331,s&3860
        c=base(s)+cheapest(a,a,4130)+cheapest(b,b,2320)
        need=h>=2 and not (h==2 and (s&128 or (s&516 and s&72)))
        assert c>=unit*need,(s,c)
    return total-20*unit

def high_files(w):
    return [(w/'low.txt',113891,1),(w/'high4-128',37356,0),
            (w/'high512-128',37551,0),(w/'x4',6119244,0),(w/'x512',6118125,0)]


def twenty(w,r,helper):
    m=list(map(int,(w/'masks').read_text().split()))
    assert len(m)==295
    files=high_files(w)+[(r/name,n,0) for name,n in [
        ('h4-8',2763600),('h4-64',2802332),('h512-8',2799725),('h512-64',2771250)]]
    files.extend((w/f'pair{i}',n,1) for i,n in enumerate([116166,2011153,114368,3887787]))
    files.extend((w/f'base{i}',n,1) for i,n in enumerate([
        1857651,210646,1455312,1558504,627224,655229,806425,685015]))
    for i in range(8):
        for a in (4,512):
            for b in (8,64):
                n=0 if i in (3,7) else 4+2*int((i,a,b)==(1,512,8))
                files.append((r/f'l{i}-{a}-{b}',n,1))
    jobs=[(2,0,'prices2.txt')]
    for k in (3,4,5):
        jobs.extend([(k,scale,f'min{k}.txt'),(k,-scale,f'max{k}.txt')])
    lines=[str(len(jobs))]
    for k,bonus,name in jobs:
        margin=check(m,Path(name),k)
        print(name,margin,flush=True)
        if k==2:assert margin<0
        elif bonus>0:assert margin<-(4 if k==3 else 2)*scale
        else:assert margin<14*scale
        lines.append(f'{k} {bonus} {name}')
    lines.extend(f'{low} {n} {path}' for path,n,low in files)
    subprocess.run([helper,w/'masks'],input='\n'.join(lines)+'\n',text=True,check=True)

if __name__=='__main__':
    if not __debug__:raise RuntimeError("checks need assertions")
    twenty(Path(sys.argv[1]),Path(sys.argv[2]),sys.argv[3])
