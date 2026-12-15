"""Search for small integer membership prices. The verifier does not need OR-Tools."""
import csv
import sys
from pathlib import Path
from ortools.sat.python import cp_model as cp
sys.path.insert(0,str(Path('../multiset_indicator_flag_20261214').resolve()))
from incidence import incidence

masks,_ = incidence(Path(sys.argv[1]))
pts = sorted(masks)
model = cp.CpModel()
variables = {}
scale = 10
with open(sys.argv[2]) as src:
    for line in src:
        scope,w,*row = map(int,line.split())
        if not all(any((masks[pts[i]]&g).bit_count()>=2 for i in row) for g in (4130,2320)):
            continue
        terms = []
        for i in row:
            for t in range(13):
                if masks[pts[i]] & scope & (1<<t):
                    if (i,t) not in variables:
                        variables[i,t] = model.new_int_var(0,4*scale,'')
                    terms.append(variables[i,t])
        model.add(sum(terms)>=scale*w)
model.add(sum(variables.values())<28*scale)
model.minimize(sum(variables.values()))
s = cp.CpSolver()
s.parameters.num_workers = 4
s.parameters.max_time_in_seconds = 30
status = s.solve(model)
print(s.status_name(status),s.objective_value,s.best_objective_bound)
assert status in (cp.OPTIMAL,cp.FEASIBLE)
with open(sys.argv[3],'w') as f:
    out = csv.writer(f,lineterminator='\n')
    out.writerow(['u','v','r','t','price'])
    for (i,t),var in sorted(variables.items()):
        if s.value(var):
            out.writerow([*pts[i],t,s.value(var)])
