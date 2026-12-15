"""Separate rank, evaluation and exhaustive checks against #2849 arithmetic."""
import csv
import itertools as it
import sys
import unittest
from collections import Counter
from pathlib import Path

import cubic

sys.path.insert(0, str(Path(__file__).resolve().parent.parent/'multiset_arity_20261214'))
import test_arity as old


def field(q):
    return cubic.Field(*{4: (2, [1, 1]), 9: (3, [1, 0])}.get(q, (q, [0])))


def features(f, pts):
    return [[1, *x, *(f.m[a][b] for a, b in it.combinations_with_replacement(x, 2))]
            for x in pts]


def bound(f, pts):
    rank = f.rank(features(f, pts))
    k = f.rank([[1, *x] for x in pts])
    a = 0
    while rank+a*k+a*(a-1)//2+(a if len(f.m) > 2 else 0) < len(pts):
        a += 1
    return a


def audit(f, pts, d, table):
    a = table['a']
    m = d+a
    n = len(pts)
    assert len(table['labels']) == n
    assert all(len(y) == a and all(0 <= b < len(f.m) for b in y) for y in table['labels'])
    lifted = [list(x)+y for x, y in zip(pts, table['labels'])]
    evals = features(f, lifted)
    assert f.rank(evals) == n
    if a:
        subset = table['obstruction']
        assert len(subset) == len(set(subset)) and all(0 <= i < n for i in subset)
        assert bound(f, [pts[i] for i in subset]) == a
    terms = [t for j in range(4) for t in it.combinations_with_replacement(range(m), j)]
    idx = {t: i for i, t in enumerate(terms)}
    s = m+1
    h = s*m//2
    lower, top2, top3 = [], [], []
    tails = table['tails']
    assert len(set(tails)) == len(tails) and all(len(t) < 3 for t in tails)
    for head, coeff in table['rows']:
        assert len(head) in (2, 3) and len(coeff) == len(tails)
        row = [0]*len(terms)
        row[idx[head]] = 1
        for t, x in zip(tails, coeff):
            row[idx[t]] = f.a[row[idx[t]]][f.neg[x]]
        for point, v in zip(lifted, evals):
            value = 1
            for j in head:
                value = f.m[value][point[j]]
            assert f.dot([v[idx[t]] for t in tails], coeff) == value
        if len(head) == 2:
            lower.append(row[:s+h])
            top2.append(row[s:s+h])
            for j in range(m):
                product = [0]*(len(terms)-s-h)
                for t, x in zip(terms[s:s+h], row[s:s+h]):
                    product[idx[tuple(sorted(t+(j,)))]-s-h] = x
                top3.append(product)
        else:
            top3.append(row[s+h:])
    # Subtract equal cubic heads to recover lower relations for pure tables.
    seen = {}
    for head, coeff in table['rows']:
        if len(head) == 3:
            if head in seen:
                diff = [0]*(s+h)
                for t, x, y in zip(tails, coeff, seen[head]):
                    diff[idx[t]] = f.a[x][f.neg[y]]
                lower.append(diff)
            seen[head] = coeff
    assert f.rank(lower) == s+h-n
    assert f.rank(top3) == len(terms)-s-h
    assert table['regularity'] == (2 if f.rank(top2) == h else 3)
    return len(table['rows']), sum(len(r) for _, r in table['rows'])


def brute(f, pts, a):
    # Compare all possible assignments, stopping at the first full rank.
    for flat in it.product(range(len(f.m)), repeat=a*len(pts)):
        lifted = [list(x)+list(flat[i*a:(i+1)*a]) for i, x in enumerate(pts)]
        if f.rank(features(f, lifted)) == len(pts):
            return True
    return False


class Checks(unittest.TestCase):
    def test_cubic(self):
        for q, d in [(2, 3), (3, 2)]:
            grid = list(it.product(range(q), repeat=d))
            f, k = old.Field(q), field(q)
            counts = Counter()
            for mask in range(1 << len(grid)):
                pts = [x for i, x in enumerate(grid) if (mask >> i) & 1]
                table = cubic.construct(k, d, pts)
                audit(f, pts, d, table)
                a = table['a']
                counts[a] += 1
                self.assertEqual(a, max(bound(f, list(g)) for j in range(len(pts)+1)
                                        for g in it.combinations(pts, j)))
                self.assertLessEqual(a, 1)
                self.assertEqual([brute(f, pts, b) for b in range(a+1)], [False]*a+[True])
            print('subset counts', q, sorted(counts.items()))

    def test_line(self):
        pts = [[x, 0] for x in range(7)]+[[2, 1]]
        f = old.Field(7)
        table = cubic.construct(field(7), 2, pts)
        self.assertEqual(bound(f, pts), 1)
        self.assertEqual(table['a'], 2)
        self.assertEqual(table['obstruction'], list(range(7)))
        audit(f, pts, 2, table)

    def test_exchange(self):
        # Greedy assigns the first six to quadratics, leaving four collinear
        # points for one affine block and one singleton. A swap is necessary.
        pts = [[0,1],[1,1],[2,1],[0,2]]+[[i,0] for i in range(6)]
        f = old.Field(7)
        self.assertEqual(f.rank(features(f, pts[:6])), 6)
        self.assertEqual(f.rank([[1, *p] for p in pts[6:]]), 2)
        t = cubic.construct(field(7), 2, pts)
        self.assertEqual(t['a'], 1)
        self.assertTrue(any(y[0] for y in t['labels'][:6]))
        audit(f, pts, 2, t)

    def test_nonprime(self):
        for q in (4, 9):
            pts = list(it.product(range(q), repeat=2))[:16]
            audit(old.Field(q), pts, 2, cubic.construct(field(q), 2, pts))


def panel(dest):
    results = []
    fields = {q: (old.Field(q), field(q)) for q in [2, 3, 4, 9]}
    with (dest/'parent'/'cases.csv').open() as stream:
        pairs = zip(old.panel(), csv.DictReader(stream), strict=True)
        for (q, d, mask, case), base in pairs:
            f, k = fields[q]
            nodes = [i for i in range(q) if mask >> i & 1]
            pts = [e[1:] for e in f.solutions(nodes, d, case)]
            assert [base[x] for x in ['q','d','mask','case']] == list(map(str, [q,d,mask,case]))
            n = len(pts)
            rank = f.rank([[1, *x] for x in pts])
            s = d+1+n-rank
            rows = s*(s-1)//2+(d == 1 and n < 2)
            assert [int(base[x]) for x in ['n','k','s','rows','bytes']] == [
                n, rank, s, rows, s*(s+rows)]
            t = cubic.construct(k, d, pts)
            count, size = audit(f, pts, d, t)
            exact = t if t['regularity'] == 3 else cubic.construct(k, d, pts, True)
            assert exact['regularity'] == 3
            erows, ebytes = audit(f, pts, d, exact)
            a = t['a']
            assert a <= n-rank
            results.append(dict(q=q, d=d, mask=mask, case=case, n=n, global_bound=bound(f, pts),
                                old_aux=n-rank, aux=a, reg=t['regularity'], old_rows=rows,
                                rows=count, exact_rows=erows, old_bytes=s*(s+rows), bytes=size,
                                exact_bytes=ebytes, label_bytes=n*a))
    assert len(results) == 1002
    with (dest/'costs.csv').open('w') as stream:
        writer = csv.DictWriter(stream, results[0].keys(), lineterminator='\n')
        writer.writeheader()
        writer.writerows(results)
    with (dest/'summary.csv').open('w') as stream:
        out = csv.writer(stream, lineterminator='\n')
        cols = 'old_aux aux old_rows rows exact_rows old_bytes bytes exact_bytes label_bytes'.split()
        out.writerow(['group','cases','fewer_aux','fewer_bytes','fewer_exact_bytes','gap',*cols])
        for group in [1,2,3,4,5,6,'reg3','all']:
            part = [r for r in results if group in (r['d'], 'all') or
                    (group == 'reg3' and r['reg'] == 3)]
            out.writerow([group,len(part),sum(r['aux'] < r['old_aux'] for r in part),
                          sum(r['bytes'] < r['old_bytes'] for r in part),
                          sum(r['exact_bytes'] < r['old_bytes'] for r in part),
                          sum(r['global_bound'] < r['aux'] for r in part),
                          *(sum(r[k] for r in part) for k in cols)])
    print('largest', max(results, key=lambda r: r['old_bytes']))


if __name__ == '__main__':
    if len(sys.argv) > 1:
        panel(Path(sys.argv[1]))
    unittest.main(argv=sys.argv[:1])
