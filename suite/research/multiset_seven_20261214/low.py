"""Seek sharp total-degree witnesses with and without an extra term."""
from itertools import combinations
import json
from pathlib import Path
import sys

import seven as s
from mixed import mix


def attempt(gs,seq,extra):
    pool = s.scan.search.monomials(4)
    cubic = [w for w in pool if len(w)==3 and w not in seq]
    last = [w for w in pool if len(w)==2]
    fourth = cubic if extra else [w for w in pool if len(w)>=3 and w not in seq]
    for a,b in combinations(fourth,2):
        five = seq+(a,b)
        if not gs[7].full(five):
            continue
        piv = {t:gs[t].start(five) for t in s.SQUARE}
        if any(v.count(None)!=10 for v in piv.values()):
            continue
        options = [w for w in fourth if w not in five]
        if extra:
            for x,y in combinations(options,2):
                for c in range(1,13):
                    if all(None not in mix(gs[t],piv[t],five,x,y,c) for t in s.SQUARE):
                        for z in last:
                            if all(None not in mix(gs[t],gs[t].start(five+(z,)),five+(z,),x,y,c)
                                   for t in s.LAST):
                                return [{w:1} for w in five]+[{x:1,y:c},{z:1}]
        else:
            for x in options:
                six = five+(x,)
                if sum(map(len,six))!=21:
                    continue
                if all(gs[t].full(six) for t in s.SQUARE):
                    for z in last:
                        if all(gs[t].full(six+(z,)) for t in s.LAST):
                            return [{w:1} for w in six+(z,)]


def run(dest):
    gs = [s.Grid(c) for c in s.nested.inputs(dest)]
    plans = json.loads((dest/'plans.json').read_text())
    for key,extra in [('deg23',False),('deg22',True)]:
        for i,seq in list(plans.items()):
            if not i.isdigit():
                continue
            first = tuple(next(iter(p)) for p in seq[:3])
            if extra and len(first[2])>3:
                continue
            hit = attempt(gs,first,extra)
            if hit:
                print('hit',key,i,hit)
                plans[key] = hit
                break
    print('degree work',sum(g.calls for g in gs),sum(g.probes for g in gs),
          sum(g.case.work['raw_actions'] for g in gs))
    s.nested.save(dest,'selected.json',plans)


if __name__=='__main__':
    run(Path(sys.argv[1]))
