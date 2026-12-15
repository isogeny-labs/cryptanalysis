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
def submasks(g):
    v=g
    while True:
        yield v
        if not v:break
        v=(v-1)&g

fee=price(('fee',0))
obj.SetCoefficient(fee,57)
def covers(group,heavy):
    result={}
    for sub in submasks(group):
        if not sub&heavy:continue
        val={0:0}
        def cost(u):
            if u in val:return val[u]
            v=val[u]=s.NumVar(-100,100,'')
            for i,r in enumerate(m):
                if not r&u or r&sub&~u:continue
                if u==sub:
                    if (r&heavy).bit_count()<2 or not r&sub&heavy:continue
                elif not r&(u&-u):continue
                s.Add(v<=cost(u^(r&sub))+sum(price((i,b)) for b in bits(r&sub)))
            return v
        result[sub]=cost(sub)+sum(price(('miss',b)) for b in bits(group^sub))
    return result
X,Y=covers(4331,4130),covers(3860,2320)
for a,x in X.items():
    for b,y in Y.items():
        u=a|b
        h=8-(u&L).bit_count()
        if h==0 and u&128 and (u&716).bit_count()>=4:continue
        s.Add(fee+x+y>=int(h>=2))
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
        ct.SetCoefficient(fee,1)
    print(f,len(data),flush=True)
obj.SetMinimization()
print(s.Solve(),obj.Value())
for j,v in var.items():
    if abs(v.solution_value())>1e-6:print(*j,round(v.solution_value(),6))
