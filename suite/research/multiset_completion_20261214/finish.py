"""Optional constrained completion. Only the first 41 nonzero rows are pinned."""
from collections import defaultdict
from pathlib import Path
import sys

from ortools.sat.python import cp_model

from diagnose import check


def finish(path, table, supports, output):
    fixed = [list(map(int, line.split())) for line in path.read_text().splitlines()[1:42]]
    masks = [int(line.split()[0]) for line in table.read_text().splitlines()]
    assert len(masks) == 295 and len(fixed) == 41
    left = [{i for i, a in enumerate(masks) if a >> t & 1} for t in range(13)]
    for row in fixed:
        for t, i in enumerate(row):
            if i >= 0:
                left[t].remove(i)
    model = cp_model.CpModel()
    groups = {7675: 13, 7991: 2, 7547: 1}
    by_scope = defaultdict(list)
    by_site = defaultdict(list)
    choices = []
    # Sites whose fiber-7 membership is already used can appear on 3 or 6
    # only in the one row skipping 7 or in that fiber's omission.
    forced = {t: {i for i in left[t] if masks[i] & 128 and i not in left[7]}
              for t in (3, 6)}
    with supports.open() as stream:
        for line in stream:
            scope, *v = map(int, line.split())
            assert scope in groups
            if scope == 7547 and any(len(sites) == 2 and sites.isdisjoint(v)
                                     for sites in forced.values()):
                continue
            y = model.new_bool_var('')
            choices.append((scope, v, y))
            by_scope[scope].append(y)
            for i in v:
                for t in range(13):
                    if scope & masks[i] & (1 << t):
                        assert i in left[t]
                        by_site[i, t].append(y)
    for t, sites in enumerate(left):
        omit = []
        for i in sites:
            y = model.new_bool_var('')
            omit.append(y)
            model.add_exactly_one(by_site[i, t] + [y])
            if t in forced and len(forced[t]) == 2 and i not in forced[t]:
                model.add(y == 0)
        model.add_exactly_one(omit)
    for s, count in groups.items():
        print(s, len(by_scope[s]), flush=True)
        model.add(sum(by_scope[s]) == count)
    solver = cp_model.CpSolver()
    solver.parameters.num_workers = 3
    solver.parameters.cp_model_presolve = False
    solver.parameters.symmetry_level = 0
    solver.parameters.max_time_in_seconds = 60
    status = solver.solve(model)
    if status not in (cp_model.FEASIBLE, cp_model.OPTIMAL):
        raise SystemExit(solver.status_name(status))
    for s, v, y in choices:
        if solver.value(y):
            row = [next((i for i in v if masks[i] & s & (1 << t)), -1) for t in range(13)]
            fixed.append(row)
            for t, i in enumerate(row):
                if i >= 0:
                    left[t].remove(i)
    assert all(len(sites) == 1 for sites in left)
    with output.open('x') as f:
        print(*(next(iter(sites)) for sites in left), file=f)
        for row in fixed:
            print(*row, file=f)
    assert not check(output, 18)


if __name__ == '__main__':
    finish(*map(Path, sys.argv[1:]))
