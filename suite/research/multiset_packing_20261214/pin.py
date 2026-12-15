"""Pin selected proper low columns, complete the palette by decreasing multiplicity."""
from pathlib import Path
import sys,random
root=Path(sys.argv[1])
m=list(map(int,(root/'masks').read_text().split()))
def pool():
    for line in (root/'low.txt').read_text().splitlines():
        s,*v=map(int,line.split())
        if sum(m[p] for p in v)==s:
            yield set(v)
low=list(pool())
def union(c):
    r=0
    for p in c:
        assert not r&m[p]
        r|=m[p]
    return r
def generate(k):
    colors=[set() for _ in range(58)]
    if len(sys.argv)>4:
        low[:]=[set(map(int,r.split())) for r in Path(sys.argv[4]).read_text().splitlines()]
    else:
        random.shuffle(low)
    used=set()
    n=0
    for c in low:
        if not (c&used):
            n+=1
            colors[n]=c.copy()
            used.update(c)
            if n==k:break
    if n<k:return
    full=next((j for j in range(1,k+1) if union(colors[j])==8191),None)
    if full:
        colors[0]=colors[full]
        colors[full]=colors[k]
        colors[k]=set()
        free=list(range(k,58))
    else:
        free=[0]+list(range(k+1,58))
    for g,heavy in [(4131,4130),(3344,2320)]:
        remaining=[i for i,v in enumerate(m) if i not in used and v&g]
        random.shuffle(remaining)
        remaining.sort(key=lambda p:((m[p]&heavy).bit_count()>=2,(m[p]&g).bit_count(),bool(m[p]&128)),reverse=True)
        for p in remaining:
            options=[j for j in free if not union(colors[j])&m[p]]
            if not options:return
            j=0 if 0 in options and (m[p]&g).bit_count()==1 else random.choice(options)
            colors[j].add(p)
            used.add(p)
    remaining=list(set(range(len(m)))-used)
    random.shuffle(remaining)
    remaining.sort(key=lambda p:(bool(m[p]&128),m[p].bit_count()),reverse=True)
    for p in remaining:
        options=[j for j in free if not union(colors[j])&m[p]]
        if not options:return
        j=0 if 0 in options else random.choice(options)
        colors[j].add(p)
    if union(colors[0])==8191:
        return colors

if __name__=='__main__':
    seed,k=map(int,sys.argv[2:4])
    random.seed(seed)
    for _ in range(2000):
        colors=generate(k)
        if colors:break
    assert colors
    for i,line in enumerate((root/'input').read_text().splitlines()):
        fields=line.split()
        fields[1]=str(next(j for j,c in enumerate(colors) if i in c))
        print(*fields)
