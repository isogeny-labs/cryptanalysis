"""Explore necessary packings of full-core covers."""
import sys
from pathlib import Path
from collections import Counter, defaultdict
sys.path.insert(0,str(Path('../multiset_dictionary_20261214').resolve()))
from dual import A,B,C,D,E,dual,sig,incidence,bits


def paths(masks,scope,part,heavy):
    choices = defaultdict(list)
    for p,m in masks.items():
        if not m&part or m&scope!=m:
            continue
        for k in range(13):
            if m>>k&1:
                choices[1<<k].append((p,m))

    def more(left,path):
        if not left:
            yield path
            return
        for p,m in choices[left&-left]:
            if m&left==m:
                yield from more(left^m,path+(p,))

    for p,m in masks.items():
        if (m&heavy).bit_count()>=2 and m&part==m:
            yield from more(part^m,(p,))


def candidates(masks,scope):
    z = dual(sorted(p for p,m in masks.items() if m&scope),10)
    a = scope&(A|D|E)
    r = defaultdict(list)
    for c in paths(masks,scope,scope^a,B-1024):
        r[sig(c,z,-1)].append(c)
    for c in paths(masks,scope,a,A-1):
        for suffix in r.get(sig(c,z),[]):
            yield c+suffix


def pack(masks,scope):
    from ortools.sat.python import cp_model as cp
    rows = list(candidates(masks,scope))
    model = cp.CpModel()
    by = defaultdict(list)
    x = [model.new_bool_var('') for _ in rows]
    for row,v in zip(rows,x):
        for p in row:
            by[p].append(v)
    for vv in by.values():
        model.add_at_most_one(vv)
    model.maximize(sum(x))
    s = cp.CpSolver()
    s.parameters.num_workers = 4
    s.parameters.max_time_in_seconds = 15
    status = s.solve(model)
    print(scope,len(rows),s.status_name(status),s.objective_value,s.best_objective_bound,flush=True)
    if status in (cp.OPTIMAL,cp.FEASIBLE):
        for row,v in zip(rows,x):
            if s.value(v):
                print([masks[p] for p in row],flush=True)


if __name__=='__main__':
    masks,_ = incidence(Path(sys.argv[1]))
    for scope in [A|B|D|E,A|B|D]:
        pack(masks,scope)
