"""Independent grid evaluation, exhaustive coverage and table-size audit."""
import csv
import hashlib
import itertools as it
import json
import math
from pathlib import Path
import sys
import unittest

import nested
import direct
import fixed
sys.path.insert(0,str(nested.prior.parent/'multiset_budget_20261214'))
from test_budget import audit, old, rank, zeros

F = old.Field(13)


def lift(pts,polys):
    return [tuple(x)+tuple(sum(c*math.prod(x[int(i)] for i in w) for w,c in p.items())%13
                           for p in polys) for x in pts]


def minimum(t,a,n):
    # Ambient number of monomials in 3+a variables through degree L.
    return 1+next(L for L in range(6) if math.comb(3+a+L,L)>=n)


def check_table(r,pts,polys):
    grid = lift(pts,polys)
    D = r['D']
    assert r['regularity']==D
    # The prefix need not have minimum *count* at this budget. Audit the
    # graph in all its coordinates as a finite set with no further lift.
    tab = dict(r,a=0,labels=[[] for _ in grid],tails=list(map(tuple,r['tails'])),
               rows=[(tuple(w),v) for w,v in r['rows']])
    rows,rhs = audit(F,len(grid[0]),grid,D,tab)
    return [len(polys),max(len(w) for p in polys for w in p),sum(map(len,polys)),rows,rhs]


def size(grid,D):
    # Evaluate the entire ordered word list, including nonminimal dependences.
    # A relation is retained iff no nonlinear immediate divisor is dependent.
    piv = {}
    dependent = set()
    linear = total = 0
    for d in range(D+1):
        if d==D-1:
            assert len(piv)<len(grid)
        if d==D:
            assert len(piv)==len(grid)
        for w in it.combinations_with_replacement(range(len(grid[0])),d):
            if len(piv)<len(grid):
                v = [math.prod(x[i] for i in w)%13 for x in grid]
                for j in reversed(range(len(v))):
                    if not v[j]:
                        continue
                    if j not in piv:
                        b = pow(v[j],-1,13)
                        piv[j] = [a*b%13 for a in v]
                        break
                    c = v[j]
                    v = [(a-c*b)%13 for a,b in zip(v,piv[j])]
                else:
                    j = -1
                if j>=0:
                    continue
            if d==1:
                linear += 1
            elif d>=2:
                if all(w[:i]+w[i+1:] not in dependent for i in range(d)):
                    total += 1
                dependent.add(w)
    rows = total+linear
    return rows,rows*(len(grid)+linear)


def check(dest):
    points = [[x for _,x in zeros(t)] for t in range(13)]
    assert max(map(len,points))==57 and len(points[1])==56
    for t,pts in enumerate(points):
        for a in (1,2,3):
            assert minimum(t,a,len(pts))==nested.target(a,t)
    winners = json.loads((dest/'winners.json').read_text())
    trace = json.loads((dest/'trace.json').read_text())
    tested = {}
    for ps,t,L,r in trace:
        assert L+1==minimum(t,len(ps),len(points[t]))
        assert rank(F,lift(points[t],ps),L)==r
        if all(len(p)==1 and list(p.values())==[1] for p in ps):
            key = tuple(next(iter(p)) for p in ps)
            tested.setdefault(key,{})[t] = r==len(points[t])

    def succeeds(key):
        tests = tested[key]
        if not all(tests.values()):
            return False
        a = len(key)
        need = {t for t,g in enumerate(points)
                if minimum(t,a,len(g))<minimum(t,a-1,len(g))}
        assert need<=tests.keys()
        return True

    with (dest/'scan.csv').open() as src:
        roots = [x for x,y,c,*ds in list(csv.reader(src))[1:] if not y and
                 all(int(d)==minimum(t,1,len(points[t])) for t,d in enumerate(ds))]
    assert len(roots)==72 and min(map(len,roots))==4
    words = [''.join(w) for d in (2,3,4) for w in it.combinations_with_replacement('012',d)]
    pairs = [[x,y] for x in roots if len(x)==4 for y in words
             if len(y)==4 and y!=x and succeeds((x,y))]
    triples = [[x,y,z] for x,y in pairs for z in words if z not in (x,y) and succeeds((x,y,z))]
    assert pairs==winners['pairs'] and triples==winners['triples']
    assert len(pairs)==5 and len(triples)==73
    cache = {}
    with (dest/'sizes.csv').open() as src:
        for seq,(x,y,z,*fields) in zip(triples,list(csv.reader(src))[1:],strict=True):
            assert seq==[x,y,z]
            for a in (1,2,3):
                key = tuple(seq[:a])
                if key not in cache:
                    vals = [size(lift(g,[{w:1} for w in key]),minimum(t,a,len(g)))
                            for t,g in enumerate(points)]
                    cache[key] = list(map(sum,zip(*vals)))
                assert cache[key]==list(map(int,fields[2*a-2:2*a]))
    print('direct ranks',len(trace),'surveyed prefixes',len(cache),flush=True)


    with (dest/'actions.jsonl').open() as stream:
        source = [json.loads(next(stream)) for _ in range(13)]
    base = Path(fixed.__file__).parent
    banks = json.loads((base/'formulas.json').read_text())
    previous,_ = fixed.apply(source,banks)
    digest = hashlib.sha256((json.dumps(previous,separators=(',',':'))+'\n').encode()).hexdigest()
    assert digest==(base/'outputs.sha256').read_text().splitlines()[1].split()[0]
    direct.apply(dest/'actions.jsonl',dest/'prior.json')
    raw = (dest/'prior.json').read_bytes()
    assert hashlib.sha256(raw).hexdigest()==(nested.prior/'outputs.sha256').read_text().split()[0]
    ref = {r['t']:r for r in json.loads(raw) if r['mode']=='mono'}
    first = {t:check_table(r,points[t],[r['p']]) for t,r in ref.items()}
    keys = {(t,minimum(t,a,len(g))) for t,g in enumerate(points) for a in (1,2,3)}
    oldcost = {(r['t'],r['D']):check_table(r,points[r['t']],banks[r['bank']][:r['a']])
               for r in previous if (r['t'],r['D']) in keys}
    assert set(oldcost)==keys
    def score(seq):
        return sum(cache[tuple(seq[:a])][1] for a in (1,2,3))
    best = min(triples,key=score)
    assert score(best)==81751 and score(triples[0])==82452
    assert min(score(x) for x in triples if x[0]=='0001')==82452
    plans = {'mono':[{w:1} for w in triples[0]], 'strict':winners['strict'],
             'compact':[{w:1} for w in best]}
    assert len({w for p in plans['strict'] for w in p})==6
    for p,e in zip(plans['strict'],[4,4,2],strict=True):
        assert len(p)==2 and all(len(w)==e and 0<c<13 for w,c in p.items())
    expected = set(it.product(plans,range(13),range(1,4)))
    tables = json.loads((dest/'tables.json').read_text())
    with (dest/'costs.csv').open() as src:
        for r,(mode,*fields) in zip(tables,list(csv.reader(src))[1:],strict=True):
            t,a,D = r['t'],r['a'],r['D']
            expected.remove((mode,t,a))
            assert D==minimum(t,a,len(points[t])) and mode==r['mode']
            assert r['p']==plans[mode][:a]
            if mode=='mono' and a==1:
                assert all(r[k]==ref[t][k] for k in ('regularity','rows','tails'))
            metrics = check_table(r,points[t],r['p'])
            assert list(map(int,fields))==[t,a,D,*metrics[1:],*oldcost[t,D],ref[t]['D'],*first[t][-2:]]
    assert not expected
    print('verified',len(tables),'graphs',len(oldcost),'degree controls',len(first),'sparse controls')


class NestedTests(unittest.TestCase):
    def test_nested(self):
        counts = [57,56,26,27,55,56,27,42,55,26,56,55,56]
        for t,n in enumerate(counts):
            for a in (1,2,3):
                self.assertEqual(nested.target(a,t),minimum(t,a,n))
        self.assertEqual(math.comb(8,3),56)


if __name__=='__main__':
    if len(sys.argv)>1 and not sys.argv[1].startswith('-'):
        check(Path(sys.argv.pop(1)))
    unittest.main()
