"""Evaluation oracle. Run only after the coefficient program has exited."""
import csv
import hashlib
import itertools as it
import json
from pathlib import Path
import sys
import unittest

import actions

parent = Path(__file__).resolve().parent.parent/'multiset_budget_20261214'
sys.path.insert(0, str(parent))
from test_budget import audit, capacity, old, rank, value, zeros


def verify_setup(f, pts, data):
    basis = data['basis']
    n = len(pts)
    assert data['columns'] == sum(1 for _ in it.combinations_with_replacement(range(data['p']), 3))
    assert len(basis) == n and basis[0] == []
    evals = [[value(f, x, word) for word in basis] for x in pts]
    assert f.rank(evals) == n
    assert len(data['actions']) == 3
    for j, op in enumerate(data['actions']):
        assert len(op) == n
        for i, row in enumerate(op):
            for x, v in zip(pts, evals):
                assert f.dot(row, v) == f.m[v[i]][x[j]]
    k = rank(f, pts, 1)
    assert k == sum(len(t) <= 1 for t in basis)
    for j in range(max(map(len, basis))+1):
        assert rank(f, pts, j) == sum(len(t) <= j for t in basis)
    return [v[k:] for v in evals]


def definitions(q, width, n, D, a, index):
    if index == 0:
        return [[int(i == j) for j in range(width)] for i in range(a)]
    seed = ':'.join(map(str, ('multiset', q, n, D, a, index-1)))
    raw = hashlib.shake_256(seed.encode()).digest(a*width)
    return [[raw[i*width+j] % q for j in range(width)] for i in range(a)]


def verify(f, pts, nonlinear, result):
    D, n, q = result['budget'], len(pts), len(f.m)
    lower, witness = -1, None
    for cert in result['certificates']:
        j = cert['restriction']
        ids = [i for i, x in enumerate(pts) if j is None or x[j] == 0]
        subset = [pts[i] for i in ids]
        h = [rank(f, subset, k) for k in range(D)]
        assert cert['ranks'] == h and cert['n'] == len(ids)
        b = next(b for b in range(n+1) if capacity(q, h, b) >= len(ids))
        assert cert['lower'] == b
        if b > lower:
            lower, witness = b, ids
    assert result['lower'] == lower
    a = result['a']
    assert a >= lower and result['optimal'] == (a == lower)
    trials = result['trials']
    last = trials[-1]['trial']
    assert [(r['a'], r['trial']) for r in trials] == [
        (b, i) for b in range(lower, a+1) for i in range(17 if b < a else last+1)]
    width = len(nonlinear[0])
    for index, r in enumerate(trials):
        defs = definitions(q, width, n, D, r['a'], r['trial'])
        labels = [[f.dot(v, c) for c in defs] for v in nonlinear]
        lifted = [list(x)+y for x, y in zip(pts, labels)]
        assert r['rank'] == rank(f, lifted, D-1)
        assert (r['rank'] == n) == (index == len(trials)-1)
        assert r['build'] == (n-1)*r['a'] and r['probes'] == r['products']+1
    assert result['definitions'] == defs
    table = dict(result, tails=list(map(tuple, result['tails'])),
                 rows=[(tuple(t), v) for t, v in result['rows']],
                 labels=labels, obstruction=witness)
    # Only the deliberately uncut diagnostic lacks a tight certificate.
    if a != lower:
        assert q == 7 and D == 3 and lower == 1 and a == 2
        table['obstruction'] = [i for i, x in enumerate(pts) if x[1] == 0]
    return audit(f, 3, pts, D, table)


def replay(dest):
    with (parent/'sweep.csv').open() as stream:
        reference = {(int(r['t']), int(r['budget'])): r for r in csv.DictReader(stream)}
    inputs, outputs = ([json.loads(line) for line in (dest/name).read_text().splitlines()]
                       for name in ('actions.jsonl', 'tables.jsonl'))
    assert len(inputs) == len(outputs) == 14
    costs, setup = [], []
    for t, (data, systems) in enumerate(zip(inputs, outputs)):
        if t < 13:
            assert data['p'] == 13
            pts = [x for _, x in zeros(t)]
            assert [r['budget'] for r in systems] == list(range(2,8))
        else:
            assert data['p'] == 7
            pts = [(i,0,0) for i in range(7)]+[(2,1,0)]
            assert len(systems) == 1 and systems[0]['budget'] == 3
            assert [c['lower'] for c in systems[0]['certificates']] == [1,2]
            # Without the cut the same search must not claim optimality.
            gap = actions.Algebra(data).search(3)
            assert gap['lower'] == 1 and gap['a'] == 2 and not gap['optimal']
            assert all(r['rank'] < 8 for r in gap['trials'][:17])
            print('uncut strict control', len(gap['trials']), 'trials, gap', gap['a']-gap['lower'])
        f = old.Field(data['p'])
        n = len(pts)
        nonlinear = verify_setup(f, pts, data)
        if t == 13:
            verify(f, pts, nonlinear, gap)
        key = t if t < 13 else 'strict'
        setup.append([key,n,data['terms'],data['columns'],data['blocks'],data['steps'],3*n*n])
        for r in systems:
            assert r['optimal'] and r['lower'] == r['a']
            rows, size = verify(f, pts, nonlinear, r)
            D, a = r['budget'], r['a']
            ref = reference.get((t, D))
            if t < 13:
                assert (n,a) == (int(ref['n']),int(ref['aux']))
            work = [sum(v[col] for v in r['trials']) for col in ('build','products','probes')]
            costs.append([key,D,n,r['regularity'],r['lower'],a,len(r['trials']),*work,
                          sum(c['probes'] for c in r['certificates']),rows,size,
                          sum(map(len, r['definitions'])),ref['rows'] if ref else '',
                          ref['bytes'] if ref else ''])
    for name, hdr, body in [
        ('setup', 't n terms columns blocks steps matrix_bytes', setup),
        ('costs', 't D n degree lower a trials build products probes bound_probes rows bytes def_bytes prior_rows prior_bytes', costs)]:
        with (dest/(name+'.csv')).open('w') as stream:
            out = csv.writer(stream, lineterminator='\n')
            out.writerow(hdr.split())
            out.writerows(body)
    for D in range(2,8):
        part = [r for r in costs if r[1] == D and r[0] != 'strict']
        print('budget', D, 'max trials', max(r[6] for r in part), 'totals',
              [sum(map(int,col)) for col in list(zip(*part))[5:]])


class Checks(unittest.TestCase):
    def test_actions(self):
        if __name__ == '__main__' and len(sys.argv) > 1:
            replay(Path(sys.argv[1]))
        # Empty algebra and a singleton with a dependent coordinate.
        for basis, mat in [([], []), ([[]], [[2]])]:
            algebra = actions.Algebra(dict(p=3,basis=basis,actions=[mat]))
            r = algebra.search(4)
            self.assertEqual((r['a'],r['regularity']), (0,2))
            self.assertEqual(len(r['rows']),3-len(basis))


    def test_extension(self):
        # Multiplication by X in F4[X]/(X^4-X).
        mat = [actions.unit(4, i) for i in [1,2,3,1]]
        alg = actions.Algebra(dict(p=2, h=[1,1], basis=[[],[0],[0,0],[0,0,0]], actions=[mat]))
        f = old.Field(4)
        pts = [[i] for i in range(4)]
        for D, expected in [(2,2),(3,1),(4,0)]:
            r = alg.search(D)
            self.assertEqual((r['a'], r['lower']), (expected, expected))
            labels = [[f.dot([value(f, x, t) for t in alg.basis[2:]], c)
                       for c in r['definitions']] for x in pts]
            audit(f, 1, pts, D, dict(r, labels=labels, obstruction=list(range(4))))


if __name__ == '__main__':
    unittest.main(argv=sys.argv[:1])
