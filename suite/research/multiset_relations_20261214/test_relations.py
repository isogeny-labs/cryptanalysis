"""Check all relations and short-rank bounds from independent evaluations."""
import csv
from itertools import combinations_with_replacement
import json
from pathlib import Path
import subprocess
import sys
import unittest

import basis
from test_nested import F, lift, zeros


def rank(rows):
    piv = {}
    for row in rows:
        v = dict(row)
        while v:
            j = min(v)
            a = v[j]
            if j not in piv:
                c = pow(a,-1,13)
                piv[j] = {i:c*b%13 for i,b in v.items()}
                break
            for i,b in piv[j].items():
                y = (v.get(i,0)-a*b)%13
                if y:
                    v[i] = y
                else:
                    v.pop(i,None)
    return len(piv)


def audit_short(exe,cols):
    # Keep the last column of each nonzero projective class.
    parts = {}
    zero = 0
    for j,col in reversed(list(enumerate(cols))):
        lead = next((a for a in reversed(col) if a),0)
        if not lead:
            zero += 1
            continue
        inv = pow(lead,-1,13)
        parts.setdefault(tuple(a*inv%13 for a in col),j)
    reps = list(parts.values())
    n = len(cols[0])
    blob = bytes([n])+b''.join(bytes(cols[i]) for i in reps)
    lines = subprocess.check_output([str(exe)],input=blob).splitlines()
    rels = []
    for line in lines:
        raw = list(map(int,line.split()))
        assert len(raw)==8
        row = {}
        for j,a in zip(raw[::2],raw[1::2]):
            row[j] = (row.get(j,0)+a)%13
        rels.append({j:v for j,v in row.items() if v})
    r2 = len(cols)-len(parts)
    r3 = r2+rank(r for r in rels if len(r)<=3)
    r4 = r2+rank(rels)
    return len(parts),len(lines),[zero,r2,r3,r4]


def evaluate(pts,polys):
    grid = lift(pts,polys)
    assert len(grid)==len(grid[0])+1 and F.rank([[1,*x] for x in grid])==len(grid)
    cols = [[1]*len(grid)]+[list(u) for u in zip(*grid)]
    cols.extend([a*b%13 for a,b in zip(u,v)] for u,v in combinations_with_replacement(cols[1:],2))
    return cols


def audit_stages(cols,table,rows,n,ranks):
    # Projectively equal columns have canonically proportional expansions
    # in the affine basis. Use the first member to price the whole class.
    seen = set()
    prices = {}
    for j,v in enumerate(cols):
        a = next((x for x in v if x),0)
        if not a:
            continue
        inv = pow(a,-1,13)
        key = bytes((x*inv)%13 for x in v)
        if key not in seen and j>=n:
            prices[j] = 1+sum(bool(c) for c in table['rows'][j-n][1])
        seen.add(key)
    simple = 2*ranks[1]-ranks[0]+sum(prices.values())
    # Starting from the certified short span, test each singleton head
    # in order of its affine expansion cost by a separate forward rank.
    projected = [{i:a for i,a in r.items() if i>=n} for r in rows if len(r)<=4]
    stage = sum(len(r) for r in rows if len(r)<=4)
    for price in sorted(set(prices.values())):
        cols_at_price = [{j:1} for j,c in prices.items() if c==price]
        before = rank(projected)
        projected.extend(cols_at_price)
        stage += (rank(projected)-before)*price
    assert rank(projected)==len(rows)
    return simple,stage


def audit_local(rows):
    # Only sources meeting more than half their support can save a term.
    # The rank equalities already exclude shortening any target of weight <=4.
    long = [r for r in rows if len(r)>4]
    active = {j for r in long for j in r}
    inverse = [0]+[pow(a,-1,13) for a in range(1,13)]
    for s in rows:
        if 2*len(active.intersection(s))<=len(s):
            continue
        keys = set(s)
        for r in long:
            if r is s:
                continue
            common = keys.intersection(r)
            if 2*len(common)<=len(s):
                continue
            cancellations = [0]*13
            for j in common:
                cancellations[r[j]*inverse[s[j]]%13] += 1
            assert max(cancellations)<=len(s)-len(common)


def check(dest):
    grids = [[x for _,x in zeros(t)] for t in range(13)]
    plans = basis.read(basis.parent/'plans.json')
    plans['linear'] = basis.read(Path(basis.fixed.__file__).with_name('formulas.json'))['linear']
    controls = basis.inputs(dest)
    with (basis.parent/'costs.csv').open() as f:
        prev = {(r['index'],int(r['t'])):r for r in csv.DictReader(f)}
    expected = {(k,t) for k in plans for t in range(13)}
    with (dest/'costs.csv').open() as f:
        data = list(csv.DictReader(f))
    total = 0
    initial = basis.read(dest/'ordered.json')
    for table,cost,raw,before in zip(controls,data,basis.read(dest/'rows.json'),initial,strict=True):
        name,t = cost['plan'],int(cost['t'])
        expected.remove((name,t))
        n = len(grids[t])
        m = n*(n-1)//2
        assert (name,t)==(table['index'],table['t'])
        seq = plans[name][:n-4]
        assert seq==table['p']
        cols = evaluate(grids[t],seq)
        assert table['tails']==[()]+[(i,) for i in range(n-1)]
        heads = list(combinations_with_replacement(range(n-1),2))
        assert [w for w,_ in table['rows']]==heads
        old = m+sum(sum(x!=0 for x in v) for _,v in table['rows'])
        ref = prev['6' if name=='linear' else name,t]
        assert old==m+int(ref['old_nnz' if name=='linear' else 'nnz'])
        assert len(raw)==m
        rows = []
        for pairs in raw:
            r = dict(pairs)
            assert len(r)==len(pairs)>0
            assert all(0<=i<len(cols) and 1<=v<=12 for i,v in r.items())
            images = [(cols[i],a) for i,a in r.items()]
            assert all(sum(v[j]*a for v,a in images)%13==0 for j in range(n))
            rows.append(r)
        assert rank({i:a for i,a in r.items() if i>=n} for r in rows)==m
        u,h,rs = audit_short(dest/'verify',cols)
        assert [sum(len(r)<=k for r in rows) for k in range(1,5)]==rs
        new = sum(map(len,rows))
        simple,stage = audit_stages(cols,table,rows,n,rs)
        assert [simple,stage]==[int(cost['simple']),int(cost['stage'])]
        assert 5*m-sum(rs)<=new<=int(cost["ordered"])<=stage<=simple<=old
        assert len(before)==m and sum(map(len,before))==int(cost['ordered'])
        audit_local(rows)
        total += m
        assert [int(cost[k]) for k in 'n m classes collisions r1 r2 r3 r4 lower old new'.split()]==[
            n,m,u,h,*rs,5*m-sum(rs),old,new]
    assert not expected
    plan = [r for r in data if r['plan']=='6']
    assert 2*sum(int(r['new']) for r in plan)<=sum(int(r['old']) for r in plan)
    print('verified',len(data),'systems and',total,'relations')


class RelationTests(unittest.TestCase):
    def test_relations(self):
        rows,keep = basis.compress([[0,0],[3,1],[9,3],[1,0]])
        self.assertEqual(keep,[1,3])
        self.assertEqual(rank(rows),2)
        p = {}
        self.assertIsNone(basis.reduce_vector(p,bytes([12,1,0]),2))
        self.assertEqual(basis.reduce_vector(p,bytes([1,0,1]),1),bytes([0,1,1]))


if __name__=='__main__':
    if len(sys.argv)>1 and not sys.argv[1].startswith('-'):
        check(Path(sys.argv.pop(1)))
    unittest.main()
