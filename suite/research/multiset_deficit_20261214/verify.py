"""Check rounded prices independently of the optimizer."""
from pathlib import Path
from functools import lru_cache
import sys

L=7475
scale=1000000
def bits(s):
    return [1<<j for j in range(13) if s>>j&1]

def check(m,prices,files,K):
    weight={}
    for line in prices.read_text().splitlines():
        a,b,c=line.split()
        key=(a if a in ('fee','miss','gamma') else int(a),int(b))
        assert key not in weight
        weight[key]=int(c)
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
        if h==0 and s&128 and s&516:continue
        if K==3 and h:continue
        if K==4 and h>=3:continue
        a,b=s&4331,s&3860
        c=base(s)+cheapest(a,a,4130)+cheapest(b,b,2320)
        need=h>=2 and not (h==2 and s&128 and (K==5 or s&588))
        assert c>=scale*need,(s,c)
    for path,n,low in files:
        least=10**15
        count=0
        with path.open() as stream:
            for line in stream:
                s,*row=map(int,line.split())
                score=base(s)+sum(cost(p,s) for p in row)
                if low and s&L==L:score+=gamma
                least=min(least,score)
                count+=1
        print(path.name,count,least,flush=True)
        assert count==n and least>=low*scale
    return total

def high_files(w):
    return [(w/'low.txt',113891,1),(w/'high4-128',37356,0),
            (w/'high512-128',37551,0),(w/'x4',6119244,0),(w/'x512',6118125,0)]

def common(w):
    from itertools import combinations
    low=[set(map(int,line.split()[1:])) for line in (w/'low.txt').read_text().splitlines()
         if int(line.split()[0])&L==L]
    assert len(low)==20
    for k,n in [(3,222),(4,194),(5,56),(6,0)]:
        packs=sum(sum(map(len,rows))==len(set.union(*rows)) for rows in combinations(low,k))
        print(k,packs)
        assert packs==n

def deficit(w):
    m=list(map(int,(w/'masks').read_text().split()))
    common(w)
    assert check(m,Path('prices3.txt'),high_files(w),3)==-20708429
    pairs=[(w/f'pair{i}',n,1) for i,n in enumerate([116166,2011153,114368,3887787])]
    assert check(m,Path('prices4.txt'),high_files(w)+pairs,4)==20993163
    bases=[(w/f'base{i}',n,1) for i,n in enumerate([
        1857651,210646,1455312,1558504,627224,655229,806425,685015])]
    assert check(m,Path('prices5.txt'),high_files(w)+pairs+bases,5)==20996875

if __name__=='__main__':
    if not __debug__:
        raise RuntimeError("integer checks need assertions enabled")
    deficit(Path(sys.argv[1]))
