"""Check saved formulas on independently evaluated sorted multisets."""
import csv
import itertools as it
import json
import math
from pathlib import Path
import sys
import unittest

import search
sys.path.insert(0, str(search.parent.parent/'multiset_budget_20261214'))
from test_budget import audit, old, rank, value, zeros


def independent(h, L, a, e, q=13):
    # Explicit auxiliary words and individual degree increments. No convolution.
    def H(i):
        return h[min(i, len(h)-1)] if i >= 0 else 0
    groups = []
    for j in range(1,L+1):
        count = sum(all(word.count(i) < q for i in set(word))
                    for word in it.combinations_with_replacement(range(a), j))
        for k in range(L-j+1):
            if k+e > L-j+1:
                groups.append((j*e+k, count*(H(k)-H(k-1))))
    return min((H(s)+sum(n for degree, n in groups if degree > s), s)
               for s in range(L,max(L+1,len(h))))


def degree_of_labels(f, pts, labels, e):
    if e == 0:
        return 0
    matrix = [[] for _ in pts]
    for i in range(e+1):
        for word in it.combinations_with_replacement(range(3), i):
            for row, x in zip(matrix, pts):
                row.append(value(f, x, word))
        if f.rank(matrix) == f.rank([row+y for row, y in zip(matrix, labels)]):
            return i
    raise ArithmeticError('labels exceed raw degree')


def read(dest, name):
    return json.loads((dest/(name+'.json')).read_text())


def run(dest):
    banks, tables = read(dest,'formulas'), read(dest,'tables')
    inputs, prior = [[json.loads(line) for line in (dest/(name+'.jsonl')).read_text().splitlines()]
                     for name in ('actions','tables')]
    assert [(r['t'],r['D']) for r in tables] == list(it.product(range(13),range(2,8)))
    assert {r['bank'] for r in tables} == set(banks)
    f = old.Field(13)
    records = []
    for t in range(13):
        pts = [x for _,x in zeros(t)]
        h = [rank(f, pts, j) for j in range(7)]
        n = len(pts)
        assert h[-1] == n
        for r, baseline in zip(tables[6*t:6*t+6], prior[t], strict=True):
            D, a = r['D'], r['a']
            assert D == baseline['budget']
            assert baseline['optimal'] and a == baseline['a']
            polys = banks[r['bank']][:a]
            assert len(polys) == a
            assert all(2 <= len(w) <= 6 and set(w) <= set('012') and
                       ''.join(sorted(w)) == w and 1 <= c < 13
                       for p in polys for w,c in p.items())
            labels = [[sum(c*math.prod(x[int(i)] for i in w) for w,c in p.items()) % 13
                       for p in polys] for x in pts]
            table = dict(r, labels=labels, obstruction=list(range(n)),
                         tails=list(map(tuple,r['tails'])),
                         rows=[(tuple(w),v) for w,v in r['rows']])
            rows, size = audit(f, 3, pts, D, table)
            raw = max((len(w) for p in polys for w in p),default=0)
            effective = degree_of_labels(f, pts, labels, raw)
            lower = next((e for e in range(1,7) if independent(h,D-1,a,e)[0] >= n), None) if a else 0
            assert r['lower'] == lower == effective == raw
            cap, s = independent(h,D-1,a,lower-1) if a else (0,0)
            if a:
                assert cap < n
            base = inputs[t]['basis'][h[1]:]
            prev = baseline['definitions']
            old_e = max((len(w) for row in prev for w,c in zip(base,row,strict=True) if c),default=0)
            records.append(dict(t=t,D=D,n=n,a=a,bank=r['bank'],lower=lower,cut=s,cap=cap,
                                raw=raw,e=effective,prev_e=old_e,terms=sum(map(len,polys)),
                                prev_terms=sum(c!=0 for row in prev for c in row),
                                degree=r['regularity'],prev_degree=baseline['regularity'],
                                rows=rows,prev_rows=len(baseline['rows']),
                                rhs=size,prev_rhs=sum(len(v) for _,v in baseline['rows']),
                                dense=a*(math.comb(raw+3,3)-4),prev_dense=sum(map(len,prev))))
    with (dest/'costs.csv').open('w') as stream:
        w = csv.DictWriter(stream, records[0].keys(), lineterminator='\n')
        w.writeheader()
        w.writerows(records)
    for D in range(2,8):
        group = [r for r in records if r['D'] == D]
        print('budget',D,'lower met',sum(r['lower']==r['e'] for r in group),
              'improved',sum(r['e']<r['prev_e'] for r in group),
              'totals', [sum(r[k] for r in group) for k in
                         'terms prev_terms rows prev_rows rhs prev_rhs dense prev_dense'.split()])
    keys = 'raw_actions terms prefix_tests build products probes attempts'.split()
    with (dest/'work.csv').open('w') as stream:
        out = csv.writer(stream,lineterminator='\n')
        out.writerow(['path','t',*keys])
        for mode, items in [('discovery',read(dest,'work')['work']), ('fixed',read(dest,'fixed_work'))]:
            for t, w in enumerate(items):
                out.writerow([mode,t,*(w.get(col,0) for col in keys)])
    print('shared terms',sum(len(p) for bank in banks.values() for p in bank))


class Checks(unittest.TestCase):
    def test_degree(self):
        if __name__ == '__main__' and len(sys.argv)>1:
            run(Path(sys.argv[1]))
        for q in (2,3,4,13):
            for L,a,e in it.product(range(1,6),range(5),range(1,7)):
                h = [1,4,9,16,25,36,42]
                self.assertEqual(search.capacity(q,h,L,a,e),independent(h,L,a,e,q))


if __name__ == '__main__':
    unittest.main(argv=sys.argv[:1])
