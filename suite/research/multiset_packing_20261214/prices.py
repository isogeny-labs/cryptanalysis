"""Find additive prices on large-fiber memberships and missed selections."""
from pathlib import Path
import sys,itertools
from collections import Counter,defaultdict
from ortools.linear_solver import pywraplp
root=Path(sys.argv[1])
m=list(map(int,(root/'masks').read_text().split()))
L=7475
def bits(s):
    return [1<<t for t in range(13) if s>>t&1]
def lines(s):
    for line in (root/str(s)).read_text().splitlines()[:-1]:
        yield list(map(int,line.split()))

special=set(range(len(m)))
def name(i,b):
    return (i if i in special else -m[i],b)
s=pywraplp.Solver.CreateSolver('GLOP')
var={}
def price(i):
    if i not in var:
        var[i]=s.NumVar(-100,100,str(i))
    return var[i]
obj=s.Objective()
for b in bits(8191):
    counts=Counter(name(i,b) for i in range(len(m)) if m[i]&b)
    for j,n in counts.items():
        x=price(j)
        obj.SetCoefficient(x,n)
        s.Add(x>=0)
    obj.SetCoefficient(price(('miss',b)),58-sum(counts.values()))
vals=defaultdict(list)
for group in (4131,3344):
    g=price(('group',group))
    obj.SetCoefficient(g,57)
    for sub in range(8192):
        if sub&~group:continue
        # Dynamic programming over partial covers, ignoring heavy constraints.
        val={0:0}
        for u in range(1,sub+1):
            if u&~sub:continue
            v=val[u]=s.NumVar(-100,100,'')
            seen=set()
            for i,r in enumerate(m):
                if not (r&(u&-u)) or r&sub&~u:continue
                key=tuple(name(i,b) for b in bits(r&sub))
                if key in seen:continue
                seen.add(key)
                s.Add(v<=val[u^(r&sub)]+sum(price(j) for j in key))
        vals[group].append((4-sub.bit_count(),g+val[sub]+sum(price(('miss',b)) for b in bits(group^sub))))
def small(s):
    return sum(price(('miss',b)) for b in bits(716^s) if b&716)
for a,x in vals[4131]:
    for b,y in vals[3344]:
        if a+b>=1:
            for u in range(717):
                if u&~716:continue
                s.Add(x+y+small(u)>=int(a+b>=2))
        else:
            for u in range(717):
                if u&~716 or (u.bit_count()>3 and u!=588):continue
                s.Add(x+y+small(u)>=0)

for f in ['low.txt','high4-128','high512-128']:
    data=set()
    for line in (root/f).read_text().splitlines():
        scope,*row=map(int,line.split())
        parts=tuple(sorted(name(i,b) for i in row for b in bits(m[i]&scope)))
        if (scope,parts) in data:continue
        data.add((scope,parts))
        ct=s.RowConstraint(int(f=='low.txt'),s.infinity(),'')
        for j in parts:ct.SetCoefficient(price(j),1)
        for b in bits(8191^scope):ct.SetCoefficient(price(('miss',b)),1)
        for g in [4131,3344]:ct.SetCoefficient(price(('group',g)),1)
    print(f,len(data),flush=True)
obj.SetMinimization()
print(s.Solve(),obj.Value())
for j,v in var.items():
    if abs(v.solution_value())>1e-6:print(*j,round(v.solution_value(),6))
