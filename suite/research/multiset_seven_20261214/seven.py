"""Extend the #2855 triples using coefficient actions and quadratic ranks."""
import csv
from itertools import combinations
import json
from math import comb
from pathlib import Path
import sys

parent = Path(__file__).resolve().parent.parent/'multiset_nested_20261214'
sys.path.insert(0,str(parent))
import nested
from nested import scan

SQUARE = (4,8,11)
LAST = (0,1,5,10,12)


def count(a):
    return comb(5+a,2)


def target(t,a):
    if a<=3:
        return nested.target(a,t)
    return 3 if t in nested.SMALL or a >= (5 if t==7 else 6 if t in SQUARE else 7) else 4


class Grid:
    def __init__(self,c):
        self.case = c
        self.old = c.h[2]
        self.base = [None]*(c.n-self.old)
        self.probes = self.calls = 0

    def add(self,piv,prefix,x):
        out = piv.copy()
        self.calls += 1
        for w in ('','0','1','2',*prefix,x):
            key = ''.join(sorted(x+w))
            self.probes += 1
            scan.insert(out,bytes(self.case.vector(key)[self.old:]))
        return out

    def start(self,seq):
        piv = self.base
        for j,x in enumerate(seq):
            piv = self.add(piv,seq[:j],x)
        return piv

    def full(self,seq):
        return None not in self.start(seq)


def classify(grids,seq):
    tests = SQUARE+(7,)+LAST
    bases = {t:grids[t].start(seq) for t in tests}
    ranks = [grids[t].case.n-bases[t].count(None) for t in tests]
    for t,r in zip(tests,ranks):
        deadline = next(i for i in (5,6,7) if target(t,i)==3)
        if r+count(deadline)-count(3) < grids[t].case.n:
            return ranks,'blocked'+str(t),()
    words = [w for w in scan.search.monomials(4) if w not in seq]
    pool = [w for w in words if len(w)>=3]
    # The order of positions four and five does not affect the first
    # new saturation requirement, which occurs at position five.
    for x,y in combinations(pool,2):
        five = seq+(x,y)
        row = grids[7].add(bases[7],seq,x)
        if None in grids[7].add(row,seq+(x,),y):
            continue
        partial = {}
        for t in SQUARE:
            row = grids[t].add(bases[t],seq,x)
            partial[t] = grids[t].add(row,seq+(x,),y)
            if partial[t].count(None)>count(6)-count(5):
                break
        else:
            for z in pool:
                if z in five or not all(None not in grids[t].add(partial[t],five,z)
                                         for t in SQUARE):
                    continue
                six = five+(z,)
                late = {t:grids[t].start(six) for t in LAST}
                for u in words:
                    if u not in six and all(None not in grids[t].add(late[t],six,u)
                                            for t in LAST):
                        return ranks,'mono',(x,y,z,u)
    return ranks,'exhausted',()


def run(dest):
    grids = [Grid(c) for c in nested.inputs(dest)]
    triples = json.loads((parent/'winners.json').read_text())['triples']
    statuses = scan.search.Counter()
    with (dest/'extensions.csv').open('w') as out:
        writer = csv.writer(out,lineterminator='\n')
        writer.writerow('x y z r4 r8 r11 r7 r0 r1 r5 r10 r12 status a4 a5 a6 a7'.split())
        for seq in triples:
            ranks,status,extra = classify(grids,tuple(seq))
            statuses[status] += 1
            writer.writerow([*seq,*ranks,status,*(extra or ('',)*4)])
    print('statuses',statuses,flush=True)
    print('work',sum(g.calls for g in grids),sum(g.probes for g in grids),
          sum(g.case.work['raw_actions'] for g in grids),flush=True)


if __name__=='__main__':
    run(Path(sys.argv[1]))
