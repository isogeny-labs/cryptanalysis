from packing import *
from ortools.linear_solver import pywraplp

masks,_ = incidence(Path(sys.argv[1]))
pts = sorted(masks)
keep = []
for line in open(sys.argv[2]):
    scope,w,*row = map(int,line.split())
    if all(any((masks[pts[i]]&g).bit_count()>=2 for i in row) for g in (A-1,B-1024)):
        keep.append((scope,w,row))
print(Counter(scope for scope,w,row in keep),flush=True)
for mode in ('GLOP','SCIP'):
    s = pywraplp.Solver.CreateSolver(mode)
    s.SetTimeLimit(20000)
    cons = {}
    x = []
    for k,(scope,w,row) in enumerate(keep):
        v = s.IntVar(0,s.infinity(),str(k))
        s.Objective().SetCoefficient(v,w)
        for i in row:
            for t in range(13):
                if masks[pts[i]]&scope&(1<<t):
                    if (i,t) not in cons:
                        cons[i,t] = s.RowConstraint(0,1,f'{i},{t}')
                    cons[i,t].SetCoefficient(v,1)
        x.append(v)
    s.Objective().SetMaximization()
    status = s.Solve()
    print(mode,status,s.Objective().Value(),s.Objective().BestBound(),flush=True)
    if mode=='GLOP':
        print('dual',[(k,round(c.dual_value(),4)) for k,c in cons.items() if c.dual_value()>1e-6])
    else:
        print(Counter(scope for (scope,w,row),v in zip(keep,x) if v.solution_value()>0.5))
