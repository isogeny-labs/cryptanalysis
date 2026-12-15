"""Find additive prices on large-fiber memberships and missed selections."""
from pathlib import Path
import sys
from collections import Counter
from ortools.linear_solver import pywraplp
root=Path(sys.argv[1])
K=int(sys.argv[2])
assert K in (3,4,5)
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
        if h==0 and u&128 and u&516:continue
        if K==3 and h>=1:continue
        if K==4 and h>=3:continue
        if h==2 and u&128 and (K==5 or u&588):
            s.Add(fee+x+y>=0)
            continue
        s.Add(fee+x+y>=int(h>=2))
import ctypes as ct
work=root
lib=ct.CDLL(str(work/'separate2.so'))
lib.set_k(K)
files=[root/'low.txt',root/'high4-128',root/'high512-128',work/'x4',work/'x512']
if K!=3:files.extend(work/f'pair{j}' for j in range(4))
if K==5:files.extend(work/f"base{j}" for j in range(8))
for path in files:
    n=lib.loadfile(bytes(path),int(path.name=='low.txt' or path.name.startswith(('pair','base'))))
    assert n>0
    print(path,n,flush=True)
out=(ct.c_int*(14*296*1024))()
mask=(ct.c_int*295)(*m)
values=(ct.c_double*(296*13+1))()
if K:
    gamma=s.NumVar(-100,100,"gamma")
    obj.SetCoefficient(gamma,K)
    for row in lines(L):
        s.Add(gamma+fee+sum(price(("miss",b)) for b in bits(716))+sum(price((i,b)) for i in row for b in bits(m[i]&L))>=1)
obj.SetMinimization()
s.SetSolverSpecificParametersAsString('use_dual_simplex: true use_preprocessing: false')
added=set()
for it in range(200):
    assert s.Solve()==0
    for (i,b),v in var.items():
        j=296*13 if i=='fee' else (0 if i=='miss' else i+1)*13+b.bit_length()-1
        values[j]=v.solution_value()
    n=lib.cuts(mask,values,out)
    print(it,obj.Value(),len(added),n//14,flush=True)
    if n==0:break
    for k in range(0,n,14):
        row=tuple(out[k:k+14])
        if row in added:continue
        added.add(row)
        scope=row[0]%8192
        con=s.RowConstraint(row[0]//8192,s.infinity(),'')
        con.SetCoefficient(fee,1)
        if K and scope==L and row[0]//8192:con.SetCoefficient(gamma,1)
        for b in bits(8191^scope):con.SetCoefficient(price(('miss',b)),1)
        for j in row[1:]:
            if j:
                for b in bits(m[j-1]&scope):con.SetCoefficient(price((j-1,b)),1)
else: raise RuntimeError('iteration limit')
if K: print("gamma",0,gamma.solution_value())
for j,v in var.items():
    if abs(v.solution_value())>1e-8:print(*j,round(v.solution_value(),9))
