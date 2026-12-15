"""Search one additional term first, using the square grids to prune."""
import csv
import hashlib
from itertools import combinations
from pathlib import Path
import sys
import seven as s


def mix(g,piv,prefix,x,y,c):
    out = piv.copy()
    g.calls += 1
    def vec(a,b):
        return g.case.vector(''.join(sorted(a+b)))[g.old:]
    def add(row):
        g.probes += 1
        s.scan.insert(out,bytes(v%13 for v in row))
    for w in ('','0','1','2',*prefix):
        add(a+c*b for a,b in zip(vec(w,x),vec(w,y)))
    add(a+2*c*b+c*c*d for a,b,d in zip(vec(x,x),vec(x,y),vec(y,y)))
    return out


def extend(gs,seq):
    pool = [w for w in s.scan.search.monomials(4) if len(w)>=3 and w not in seq]
    candidates = []
    for a,b in combinations(pool,2):
        five = seq+(a,b)
        piv = {}
        for t in s.SQUARE:
            piv[t] = gs[t].start(five)
            if piv[t].count(None)!=10:
                break
        else:
            candidates.append((five,piv))
    if not candidates:
        return None
    seed = ','.join(seq)
    for i in range(1500):
        raw = hashlib.shake_256(f'{seed}/{i}'.encode()).digest(48)
        five,piv = candidates[int.from_bytes(raw[:2],'little')%len(candidates)]
        ws = [w for w in pool if w not in five]
        x = ws[raw[2]%len(ws)]
        y = [w for w in s.scan.search.monomials(4) if w not in five+(x,)][raw[3]% (31-6)]
        c = 1+raw[4]%12
        if not all(None not in mix(gs[t],piv[t],five,x,y,c) for t in s.SQUARE):
            continue
        p = {x:1,y:c}
        pre = [{w:1} for w in seq]
        a,b = five[-2:]
        g = gs[7]
        if g.full(five):
            mid = [{a:1},{b:1},p]
        elif None not in mix(g,g.start(seq+(a,)),seq+(a,),x,y,c):
            mid = [{a:1},p,{b:1}]
        elif None not in mix(g,g.start(seq+(b,)),seq+(b,),x,y,c):
            mid = [{b:1},p,{a:1}]
        else:
            continue
        def finish(t,z):
            g = gs[t]
            return None not in mix(g,g.start(five+(z,)),five+(z,),x,y,c)
        for z in s.scan.search.monomials(4):
            if z not in five and all(finish(t,z) for t in s.LAST):
                return pre+mid+[{z:1}]
    return None


def run(dest):
    gs = [s.Grid(c) for c in s.nested.inputs(dest)]
    plans = {}
    with (dest/'extensions.csv').open() as src:
        for i,r in enumerate(csv.DictReader(src)):
            seq = r['x'],r['y'],r['z']
            if r['status']=='exhausted':
                p = extend(gs,seq)
                print('mixed',i,seq,p[3:] if p else None,flush=True)
                if p:
                    plans[i] = p
            elif r['status']=='mono':
                plans[i] = [{w:1} for w in seq+tuple(r['a'+str(j)] for j in range(4,8))]
    print('mixed work',sum(g.calls for g in gs),sum(g.probes for g in gs),
          sum(g.case.work['raw_actions'] for g in gs),flush=True)
    s.nested.save(dest,'plans.json',plans)


if __name__=='__main__':
    run(Path(sys.argv[1]))
