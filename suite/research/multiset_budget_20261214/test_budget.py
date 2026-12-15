"""Independent unrestricted monomial ranks and degree-truncated row spaces."""
import csv
import itertools as it
import math
import sys
import unittest
from collections import Counter
from pathlib import Path

import budget
from test_cubic import field, old
from s4 import zeros


def terms(m, j):
    return it.combinations_with_replacement(range(m), j)


def value(f, x, t):
    v = 1
    for i in t:
        v = f.m[x[i]][v]
    return v


def rank(f, pts, j):
    if not pts:
        return 0
    ts = [t for degree in range(j+1) for t in terms(len(pts[0]), degree)]
    return f.rank([[value(f, x, t) for t in ts] for x in pts])


def capacity(q, ranks, a):
    # Convolution by 1 + ... + z^(q-1), without listing exponent blocks.
    for _ in range(a):
        ranks = [sum(ranks[max(0, i-q+1):i+1]) for i in range(len(ranks))]
    return ranks[-1]


def sparse_rank(f, rows):
    piv = {}
    for r in rows:
        v = dict(r)
        while v:
            key = max(v, key=lambda t: (len(t), t))
            c = v[key]
            if key not in piv:
                inverse = f.m[c].index(1)
                piv[key] = {t: f.m[inverse][b] for t, b in v.items()}
                break
            scale = f.m[f.neg[c]]
            for t, b in piv[key].items():
                y = f.a[v.get(t, 0)][scale[b]]
                if y:
                    v[t] = y
                else:
                    v.pop(t, None)
    return len(piv)


def audit(f, d, pts, D, table):
    a = table['a']
    m = d+a
    n = len(pts)
    r = table['regularity']
    assert 2 <= r <= D
    assert len(table['labels']) == n
    lifted = []
    for x, y in zip(pts, table['labels']):
        assert len(y) == a and all(0 <= z < len(f.m) for z in y)
        lifted.append(list(x)+y)
    assert rank(f, lifted, r-1) == n
    assert r == 2 or rank(f, lifted, r-2) < n
    if a:
        indices = table['obstruction']
        assert len(set(indices)) == len(indices) and all(0 <= i < n for i in indices)
        subset = [pts[i] for i in indices]
        ranks = [rank(f, subset, j) for j in range(D)]
        assert capacity(len(f.m), ranks, a-1) < len(subset)
    tails = table['tails']
    assert len(set(tails)) == len(tails)
    assert all(all(0 <= i < m for i in t) and tuple(sorted(t)) == t for t in tails)
    rows = []
    for h, coeff in table['rows']:
        assert 2 <= len(h) <= r and len(coeff) == len(tails)
        assert tuple(sorted(h)) == h and all(0 <= i < m for i in h)
        eq = {t: f.neg[c] for t, c in zip(tails, coeff) if c}
        assert h not in eq and all(len(t) <= len(h) for t in eq)
        eq[h] = 1
        for x in lifted:
            v = 0
            for t, c in eq.items():
                v = f.a[v][f.m[c][value(f, x, t)]]
            assert v == 0
        rows.append((len(h), eq))

    def multiples(j, homogeneous):
        for deg, row in rows:
            for ell in ([j-deg] if homogeneous and deg <= j else range(j-deg+1)):
                for w in terms(m, ell):
                    yield {tuple(sorted(t+w)): c for t, c in row.items()
                           if not homogeneous or len(t) == deg}

    for j in [r-1, r]:
        full = sparse_rank(f, multiples(j, True)) == math.comb(m+j-1, j)
        assert full == (j == r)
    assert sparse_rank(f, multiples(r, False)) == math.comb(m+r, r)-n
    return len(rows), sum(len(v) for _, v in table['rows'])


def brute(f, pts, D, a):
    for flat in it.product(range(len(f.m)), repeat=a*len(pts)):
        lifted = [x+flat[i*a:(i+1)*a] for i, x in enumerate(pts)]
        if rank(f, lifted, D-1) == len(pts):
            return True
    return False


class Checks(unittest.TestCase):
    def test_budget(self):
        for q, d in [(2,3), (3,2)]:
            f, k = old.Field(q), field(q)
            grid = list(it.product(range(q), repeat=d))
            sets = [[x for i, x in enumerate(grid) if mask >> i & 1]
                    for mask in range(1 << len(grid))]
            ranks = [[rank(f, pts, j) for j in range(5)] for pts in sets]
            for D in range(2, 6):
                counts = Counter()
                direct = 0
                for mask, pts in enumerate(sets):
                    t = budget.construct(k, d, pts, D)
                    audit(f, d, pts, D, t)
                    a = t['a']
                    counts[a] += 1
                    for b in range(a+1):
                        feasible = all(capacity(q, ranks[i][:D], b) >= len(sets[i])
                                       for i in range(mask+1) if i & mask == i)
                        self.assertEqual(feasible, b == a)
                        if q**(b*len(pts)) <= 100000:
                            direct += 1
                            self.assertEqual(brute(f, pts, D, b), b == a)
                print('small', q, D, direct, sorted(counts.items()))

    def test_exchange(self):
        pts = [(0,1),(1,1),(2,1),(0,2)]+[(i,0) for i in range(6)]
        t = budget.construct(field(7), 2, pts, 3)
        self.assertEqual(t['a'], 1)
        self.assertTrue(any(y[0] for y in t['labels'][:6]))
        audit(old.Field(7), 2, pts, 3, t)
        # A proper subset certifies the failure at one auxiliary.
        pts = [(i,0) for i in range(7)]+[(2,1)]
        t = budget.construct(field(7), 2, pts, 3)
        self.assertEqual(t['obstruction'], list(range(7)))
        audit(old.Field(7), 2, pts, 3, t)

    def test_bounded_powers(self):
        for q, d, expected in [(2,7,2), (3,3,1), (4,3,3)]:
            pts = sorted(it.product(range(q), repeat=d), key=lambda x: (sum(x), x))[:94]
            t = budget.construct(field(q), d, pts, 4)
            self.assertEqual(t['a'], expected)
            f = old.Field(q)
            audit(f, d, pts, 4, t)
            if q == 2:
                h = [rank(f, pts, j) for j in range(4)]
                self.assertEqual(h, [1,8,29,64])
                self.assertLess(capacity(q, h, 1), len(pts))
                self.assertGreaterEqual(sum(h), len(pts))

    def test_extensions(self):
        for q in [4, 9]:
            f, k = old.Field(q), field(q)
            pts = list(it.product(range(q), repeat=2))[:16]
            for D in range(2, 9):
                t = budget.construct(k, 2, pts, D)
                audit(f, 2, pts, D, t)
        for q in [2,3,4]:
            for a in range(4):
                for j in range(8):
                    expected = sum(sum(x) == j for x in it.product(range(q), repeat=a))
                    self.assertEqual(len(list(budget.reduced(a, j, q))), expected)


def profile(t, pts):
    """Check a dual degree-five obstruction and an invertible degree-six minor."""
    k, f = field(13), old.Field(13)
    ranks = [rank(f, pts, j) for j in range(7)]
    n = len(pts)
    assert ranks[5] < n == ranks[6]
    low = [u for j in range(6) for u in terms(3, j)]
    span = budget.Span(k, len(low))
    for i, x in enumerate(pts):
        c = span.insert(i, [value(f, x, u) for u in low])
        if c is not None:
            weights = [(-c.get(j, 0)) % 13 for j in range(n)]
            weights[i] = 1
            break
    assert any(weights)
    for u in low:
        assert sum(w*math.prod(x[i] for i in u) for x, w in zip(pts, weights)) % 13 == 0
    high = low+list(terms(3, 6))
    basis = budget.Span(k, n)
    for i, u in enumerate(high):
        basis.insert(i, budget.column(k, pts, u))
    assert len(basis.keys) == n
    assert f.rank([[value(f, x, high[j]) for j in basis.keys] for x in pts]) == n

    # Normalize each affine line by its first varying coordinate.
    lines = Counter()
    for x, y in it.combinations(pts, 2):
        z = [(b-a) % 13 for a, b in zip(x, y)]
        i = next(i for i, v in enumerate(z) if v)
        u = [v*pow(z[i], -1, 13) % 13 for v in z]
        lines[tuple(u+[(a-x[i]*b) % 13 for a, b in zip(x, u)])] += 1
    pairs = max(lines.values())
    longest = (1+math.isqrt(1+8*pairs))//2
    assert math.comb(longest, 2) == pairs
    return [t, *ranks, longest, ' '.join(map(str, weights)), ' '.join(map(str, basis.keys))]


def sweep(dest):
    k, f = field(13), old.Field(13)
    with (Path(__file__).resolve().parent.parent/'multiset_cubic_20261214'/'s4.csv').open() as src:
        baseline = list(csv.DictReader(src))
    assert [int(r['t']) for r in baseline] == list(range(13))
    results = []
    profiles = []
    for t, parent in enumerate(baseline):
        pts = [x for _, x in zeros(t)]
        n = len(pts)
        assert n == int(parent['n'])
        profiles.append(profile(t, pts))
        for D in range(2, n+2):
            table = budget.construct(k, 3, pts, D)
            rows, size = audit(f, 3, pts, D, table)
            a = table['a']
            assert table['regularity'] <= D
            if D <= 3:
                assert a == int(parent['old_aux' if D == 2 else 'aux'])
            results.append([t,n,D,table['regularity'],a,3+a,rows,size,n*a])
            assert (rank(f, pts, D-1) == n) == (a == 0)
            if not a:
                break
        assert a == 0
    with (dest/'profiles.csv').open('w') as stream:
        out = csv.writer(stream, lineterminator='\n')
        out.writerow('t,h0,h1,h2,h3,h4,h5,h6,longest_line,weights,minor'.split(','))
        out.writerows(profiles)
    with (dest/'sweep.csv').open('w') as stream:
        out = csv.writer(stream, lineterminator='\n')
        out.writerow('t,n,budget,degree,aux,variables,rows,bytes,labels'.split(','))
        out.writerows(results)
    for D in sorted(set(r[2] for r in results)):
        part = [r for r in results if r[2] == D]
        print('budget', D, len(part), 'totals', [sum(col) for col in list(zip(*part))[4:]])
    print('thresholds', [r[2] for r in results if not r[4]])


if __name__ == '__main__':
    if len(sys.argv) > 1:
        sweep(Path(sys.argv[1]))
    unittest.main(argv=sys.argv[:1])
