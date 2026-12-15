"""Audit the three policies, integer minima, matrix sizes and costs."""
import csv
import lzma
import unittest
from collections import Counter
from math import comb
from pathlib import Path

ROOT = Path(__file__).resolve().parent
BASE = ROOT.parent / 's4_qbudget_20261213'
POLICIES = ('parent', 'direct', 'nested', 'repeat')


def read(path):
    with lzma.open(path, 'rt') as stream:
        return list(csv.DictReader(stream))


def key(row):
    return row['mask'], row['t']


def totals():
    data = [read(BASE/'compact.csv.xz')] + [
        read(ROOT/(p+'.csv.xz')) for p in POLICIES[1:]]
    complete = read(BASE/'results.csv.xz')
    ranks = iter(read(ROOT/'ranks.csv.xz'))
    previous = read(BASE/'compact-ranks.csv.xz')
    assert len(set(map(key, complete))) == len(complete) == 891
    costs = {p: Counter() for p in POLICIES}
    traces = {p: Counter() for p in POLICIES}
    changes = Counter()
    forced = set()
    for full, old, *systems in zip(complete, previous, *data, strict=True):
        v = 3 + int(full['aux'])
        w = comb(v+3, 3)
        n = int(full['dim'])
        degree = int(old['dreg'])
        r = int(old['free'])
        lines = v-r
        q = comb(r+2, 2)-n
        assert int(full['rows']) == lines+q
        assert key(full) == key(old)
        if degree == 2:
            assert r == n-1
            minimum = once = repeated = q
        else:
            assert degree == 3 and lines == 0 and r == int(full['h1'])+v-4
            t = comb(r+2, 3)
            minimum = next(j for j in range(q+1) if r*j >= t)
            once = next(j for j in range(q+1) if (r+1)*j >= t+q)
            repeated = next(j for j in range(q+1) if r*j > t or (r*j == t and j == q))
            assert once == repeated
        if once > minimum:
            assert once == minimum+1
            forced.add(key(full))
        for policy, row in zip(POLICIES, systems, strict=True):
            a = next(ranks)
            assert key(row) == key(a) == key(full) and a['policy'] == policy
            assert all(row[k] == full[k] for k in full.keys()-{'rows','mul','add'})
            assert int(a['dreg']) == degree and int(a['linear']) == lines
            g = int(a['quadratic'])
            assert g == (minimum if policy == 'parent' else once)
            assert int(row['rows']) == lines+g
            assert int(a['h1']) == lines and int(a['h3']) == comb(v+2, 3)
            assert int(a['h2']) == comb(v+1, 2)-comb(r+1, 2)+g
            assert int(a['target']) == w-n
            height = lines*comb(v+2, 2) + g*(v+1)
            assert int(a['width']) == w and int(a['rows']) == height
            trace = tuple(map(int, a['deficits'].split(':')))
            assert int(a['rank']) == w-n-trace[-1]
            expected = (0,)
            if policy == 'parent' and once > minimum:
                expected = (q-minimum,)
            if policy in ('parent', 'repeat') and key(row) in {('7675','3'), ('8059','6')}:
                expected = (1,0)
            assert trace == expected
            assert int(a['processed']) == height + (v*(q-1) if len(trace)==2 else 0)
            for op in ('mul','add'):
                assert int(row[op]) == int(full[op])+int(row['mix'])
            if policy != 'parent':
                assert int(row['append']) == (policy != 'direct' and once > minimum)
                delta = int(row['mul'])-int(systems[0]['mul'])
                changes[policy, (delta>0)-(delta<0)] += 1
            traces[policy][trace] += 1
            c = costs[policy]
            for k in ('mul','add','inv','mix','rows','setup_mul'):
                c[k] += int(row[k])
            c['width'] += w
            c['height'] += height
            c['processed'] += int(a['processed'])
            c['dense'] += w*height
            c['peak'] = max(c['peak'], w*height)
            c['initial_gap'] += trace[0]
            c['total_mul'] += int(row['mul'])+int(row['setup_mul'])
    assert next(ranks,None) is None
    with open(ROOT/'nested.csv') as stream:
        nested = list(csv.DictReader(stream))
    assert len(nested) == len(forced) and set(map(key,nested)) == forced
    assert all(r['code']==r['loss']==r['trace']=='0' for r in nested)
    return costs, traces, changes


class AffineTest(unittest.TestCase):
    def test_affine(self):
        costs,traces,changes = totals()
        self.assertEqual(costs['parent']['rows'], 16246)
        for p in POLICIES[1:]:
            self.assertEqual(costs[p]['rows'], 16768)
        self.assertEqual(traces['direct'][(0,)], 891)
        self.assertEqual(traces['nested'][(0,)], 891)
        self.assertEqual(traces['repeat'][(1,0)], 2)
        self.assertEqual(changes['repeat',0], 891)


if __name__ == '__main__':
    for table in totals():
        for name, values in table.items():
            print(name, values)
