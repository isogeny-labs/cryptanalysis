"""Select disjoint low and high supports as a starting point for completion."""
from pin import *
from ortools.sat.python import cp_model
k,j,seed=map(int,sys.argv[2:5])
random.seed(seed)
random.shuffle(low)
z=len(low)
def high():
    seen=set()
    for f in ['high4-128','high512-128']:
        for line in (root/f).read_text().splitlines():
            s,*v=map(int,line.split())
            if sum(m[p] for p in v)!=s:continue
            if s!=8191 and random.random()>.06:continue
            key=tuple(sorted(v))
            if key not in seen:
                seen.add(key)
                yield set(v)
low.extend(high())
model=cp_model.CpModel()
x=[model.new_bool_var('') for c in low]
by=[[] for _ in m]
for c,v in zip(low,x):
    for p in c:by[p].append(v)
for row in by:
    if row:model.add_at_most_one(row)
for t in range(13):
    b=1<<t
    model.add(sum(v for c,v in zip(low,x) if not union(c)&b)<=58-sum(bool(a&b) for a in m))
for g,pivot in [(4131,1),(3344,1024)]:
    def rem(mask):
        return sum(1-sum(by[i]) for i,a in enumerate(m) if a&g==mask)
    for t in range(13):
        b=1<<t
        if b&(g^pivot):
            model.add(rem(pivot|b)<=rem(g^pivot^b))

model.add(sum(x[:z])==k)
model.add(sum(x[z:])==j)
model.add(sum(v for c,v in zip(low[z:],x[z:]) if union(c)==8191)>=1)
def merit(c):
    s=union(c)
    return 18*(s&716).bit_count()+8*int(bool(s&128))+random.randrange(4)
model.maximize(sum(merit(c)*v for c,v in zip(low,x)))
solver=cp_model.CpSolver()
solver.parameters.num_workers=2
solver.parameters.max_time_in_seconds=12
solver.parameters.random_seed=seed
solver.parameters.relative_gap_limit=0.02
res=solver.solve(model)
print(solver.status_name(res),solver.objective_value,solver.best_objective_bound,flush=True)
assert res in (cp_model.OPTIMAL,cp_model.FEASIBLE)
with (root/f'joint{k}-{j}-{seed}').open('w') as f:
    for c,v in zip(low,x):
        if solver.value(v):
            print(*sorted(c),file=f)
            print(union(c),[m[p] for p in c])
