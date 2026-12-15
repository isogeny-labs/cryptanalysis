"""Rebuild a necessary-condition CNF independently of the solver run."""
import explore as e

for line in open('sat.txt'):
    n, trial, count, data=line.split()
    if n!='45' or count=='exit':
        continue
    S=set()
    for tag in data.split(':'):
        x=tuple(map(int,tag))
        S.add(x+(6-sum(x),))
    assert len(S)<=45 and S<=set(e.B)
    cuts=list(e.cuts(S))
    assert len(cuts)==int(count)
    e.clauses.extend(cuts)
e.counter(45-len(e.forced))
print('p cnf',e.last,len(e.clauses))
for clause in e.clauses:
    print(*clause,0)
