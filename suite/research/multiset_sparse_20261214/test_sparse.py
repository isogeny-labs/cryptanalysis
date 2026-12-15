"""Audit the selected graphs and #2853 controls by point evaluation."""
import ast
import csv
import hashlib
import json
import math
from pathlib import Path
import sys
import unittest

import build
import scan
import fixed
sys.path.insert(0,str(build.parent.parent/'multiset_budget_20261214'))
from test_budget import audit, old, rank, zeros


def check(dest):
    with (dest/'actions.jsonl').open() as stream:
        inputs = [json.loads(next(stream)) for _ in range(13)]
    banks = json.loads((build.parent/'formulas.json').read_text())
    previous,_ = fixed.apply(inputs,banks)
    digest = hashlib.sha256((json.dumps(previous,separators=(',',':'))+'\n').encode()).hexdigest()
    assert digest == (build.parent/'outputs.sha256').read_text().splitlines()[1].split()[0]
    baseline = {(r['t'],r['D']):r for r in previous if r['a']==1}
    f = old.Field(13)
    points = [[x for _,x in zeros(t)] for t in range(13)]
    small = {2,3,6,9}
    for t,pts in enumerate(points):
        n = len(pts)
        h = [rank(f,pts,i) for i in range(7)]
        assert sum(h[:3]) < n and h[5]+1 < n == h[6]
        if t not in small:
            assert sum(h[:4]) < n and h[4]+h[3] < n

    def metrics(r,p):
        pts = points[r['t']]
        labels = [[sum(c*math.prod(x[int(i)] for i in w) for w,c in p.items())%13] for x in pts]
        tab = dict(r,a=1,labels=labels,obstruction=list(range(len(pts))),
                   tails=list(map(tuple,r['tails'])),rows=[(tuple(w),v) for w,v in r['rows']])
        rows,rhs = audit(f,3,pts,r['D'],tab)
        assert rhs == rows*len(pts)
        return [max(map(len,p)),len(p),r['regularity'],rows,rhs]

    oldcost = {k:metrics(r,banks[r['bank']][0]) for k,r in baseline.items()}
    with (dest/'scan.csv').open() as stream:
        data = list(csv.reader(stream))[1:]
    polys = [{a:1,**({b:int(c)} if b else {})} for a,b,c,*_ in data]
    assert polys == list(scan.candidates())
    best = [4 if t in small else 5 for t in range(13)]
    goals = {'mono':(best,{'0001':1}), 'cubic':(best,{'00':1,'011':1}),
             'quad':([x+1 for x in best],{'00':1,'01':1}),
             'five':([5]*13,{'000':1}), 'six':([6]*13,{'01':1})}
    expected = {(m,t,g[t]):p for m,(g,p) in goals.items() for t in range(13)}
    for t,D in baseline:
        w = ('012' if t==2 else '011') if D==4 else (
            '000' if D==5 and t not in small else '02' if D==5 and t==2 else '01')
        expected['single',t,D] = {w:1}
    assert len(expected)==95
    with (dest/'fronts.csv').open() as stream:
        fronts = list(csv.DictReader(stream))
    assert len(fronts)==35
    for row in fronts:
        mode = row['mode']
        g = {int(row['t']):int(row['D'])} if mode=='single' else dict(enumerate(goals[mode][0]))
        limit = {'mono':36,'cubic':3,'quad':2,'five':3,'six':2}.get(mode,36)
        fits = [(len(p),max(map(len,p)),i) for i,p in enumerate(polys)
                if max(map(len,p))<=limit and all(int(data[i][3+t])<=D for t,D in g.items())]
        s,e,i = min(fits)
        assert (s,e)==(int(row['support']),int(row['degree']))
        assert ast.literal_eval(row['indices'])==[j for a,b,j in fits if (a,b)==(s,e)]
        assert all(expected[mode,t,D]==polys[i] for t,D in g.items())
    tables = json.loads((dest/'tables.json').read_text())
    with (dest/'costs.csv').open() as stream:
        costs = list(csv.reader(stream))[1:]
    for r,(mode,*fields) in zip(tables,costs,strict=True):
        t,D,k = r['t'],r['D'],r['index']
        assert mode==r['mode']
        assert r['p']==expected.pop((mode,t,D))==polys[k]
        assert r['regularity']==int(data[k][3+t])
        assert list(map(int,fields))==[t,D,k,*metrics(r,r['p']),*oldcost[t,D]]
    assert not expected
    print('verified 95 graphs, 30 controls and 35 fronts')


class SparseTests(unittest.TestCase):
    def test_sparse(self):
        pool = list(scan.candidates())
        self.assertEqual(len({tuple(p.items()) for p in pool}),3633)
        self.assertEqual(sum(len(p)==1 for p in pool),2193)
        for a in range(13):
            for i in range(61):
                self.assertEqual(pow(a,i,13),pow(a,len(scan.reduced('0'*i)),13))


if __name__=='__main__':
    if len(sys.argv)>1 and not sys.argv[1].startswith('-'):
        check(Path(sys.argv.pop(1)))
    unittest.main()
