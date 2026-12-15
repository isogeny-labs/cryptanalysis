"""Independent finite-field evaluation and truncated row-rank oracle."""
from itertools import combinations_with_replacement as multisets
from functools import reduce
from pathlib import Path
import csv
import json
import subprocess
import sys
import unittest


class Field:
    def __init__(self, q):
        p = {4: 2, 9: 3}.get(q, q)

        def add(a, b):
            return (a % p + b % p) % p + p * ((a // p + b // p) % p)

        def mul(a, b):
            y, x = divmod(a, p)
            v, u = divmod(b, p)
            return (x*u-y*v) % p + p*((x*v+y*u+(q == 4)*y*v) % p)

        self.a = [[add(x, y) for y in range(q)] for x in range(q)]
        self.m = [[mul(x, y) for y in range(q)] for x in range(q)]
        self.neg = [r.index(0) for r in self.a]
        self.alpha = p if p < q else 1

    def dot(self, x, y):
        z = 0
        for b, c in zip(x, y, strict=True):
            if b and c:
                z = self.a[z][self.m[b][c]]
        return z

    def rank(self, rows):
        pivots = {}
        for row in rows:
            v = list(row)
            for j in reversed(range(len(v))):
                if v[j]:
                    if j not in pivots:
                        inv = self.m[v[j]].index(1)
                        pivots[j] = [self.m[inv][x] for x in v]
                        break
                    minus = self.m[self.neg[v[j]]]
                    v = [self.a[x][minus[y]] for x, y in zip(v, pivots[j])]
        return len(pivots)

    def solutions(self, nodes, d, case):
        for xs in multisets(nodes, d):
            e = [1] + [0]*d
            cubes = 0
            for x in xs:
                for j in range(d, 0, -1):
                    e[j] = self.a[e[j]][self.m[x][e[j-1]]]
                cubes = self.a[cubes][self.m[x][self.m[x][x]]]
            first = e[1] == self.alpha
            last = e[-1] == 0
            if dict(free=True, zero=True, unit=False, first=first, last=last,
                    both=first and last, repeat=first,
                    mixed=cubes == self.alpha and e[-1] == 1)[case]:
                yield e


def request(f, q, d, nodes, case):
    def term(t, c=1):
        return ','.join(map(str, [0]*(d-len(t)) + t + [c]))
    first = term([1]) + ';' + term([], f.neg[f.alpha])
    last = term([1]*d)
    mixed = term([3])+';'+term([], f.neg[f.alpha])+' '+last+';'+term([], f.neg[1])
    equations = dict(free='', zero='0', unit=term([]), first=first, last=last,
                     both=first+' '+last, repeat=first+' '+first, mixed=mixed)
    field = {4: '2 1,1', 9: '3 1,0'}.get(q, f'{q} 0')
    return f"{field} {d} {','.join(map(str, nodes))} {equations[case]}".strip()


def truncated(f, s, rhs, degree):
    # Rank in all columns. Full quadratic heads span the higher projection.
    mons = [t for i in range(degree+1) for t in multisets(range(1, s), i)]
    cols = {t: i for i, t in enumerate(mons)}
    pairs = list(multisets(range(1, s), 2))
    rows = []
    for t in mons:
        if len(t) > degree-2:
            break
        for j, r in enumerate(rhs):
            row = [0]*len(mons)
            row[cols[tuple(sorted(t+pairs[j % len(pairs)]))]] = 1
            for i, x in enumerate(r):
                row[cols[tuple(sorted(t+(i,))) if i else t]] = f.neg[x]
            rows.append(row)
    return len(mons)-f.rank(rows)


def verify(f, d, pts, n, k, basis, transform, rhs):
    s = d+1+n-k
    assert len(pts) == n == len(basis) and f.rank(pts) == k
    assert len(transform) == s == f.rank(transform)
    assert all(len(x) == s for x in transform+rhs)
    assert all(len(t) == d and min(t) >= 0 for t in basis)
    assert all(sum(t) <= 1 for t in basis[:k])
    assert transform[0] == [1]+[0]*(s-1)
    pairs = list(multisets(range(1, s), 2))
    assert len(rhs) == len(pairs)+(d == 1 and n < 2)
    vals = []
    for e in pts:
        v = [reduce(lambda x, y: f.m[x][y],
                    (x for x, h in zip(e[1:], t) for _ in range(h)), 1) for t in basis]
        assert v[0] == 1
        vals.append(v)
        w = v+[0]*(s-n)
        assert [f.dot(r, w) for r in transform] == e+v[k:]
        for h, r in enumerate(rhs):
            i, j = pairs[h % len(pairs)]
            assert f.dot(r, w) == f.m[w[i]][w[j]]
    assert f.rank(vals) == n
    closure = 2 if s == n or (d == 1 and n == 1) else 4 if d == 2 and n == 0 else 3
    if s <= 7:
        for degree in range(2, closure+1):
            codim = truncated(f, s, rhs, degree)
            assert codim >= n and (codim == n) == (degree == closure)
        if d == 2 and n == 0:
            assert truncated(f, s, rhs+[[0]*s], 3) == 0
    elif s > n:
        # Rank of differences from reducing X_i^2 X_j in both orders.
        products = dict(zip(pairs, rhs, strict=True))

        def multiply(row, j):
            out = [0]*s
            out[j] = row[0]
            for i, c in enumerate(row[1:], 1):
                if c:
                    r = products[min(i, j), max(i, j)]
                    out = [f.a[x][f.m[c][y]] for x, y in zip(out, r)]
            return out

        def difference(i, j):
            a = multiply(products[i, i], j)
            b = multiply(products[min(i, j), max(i, j)], i)
            return [f.a[x][f.neg[y]] for x, y in zip(a, b)]

        if not n:
            indices = [(1, 2)]+[(3 if j == 2 else 2, j) for j in range(1, s)]
        elif s-n == 1:
            indices = [(1, n)]
        else:
            indices = [(i, i+1 if i+1 < s else n) for i in range(n, s)]
        assert f.rank(map(lambda ij: difference(*ij), indices)) == s-n
    return [n, k, s, len(rhs), closure, s*(s+len(rhs))]


def panel():
    for q in [2, 3, 4]:
        for d in range(1, 6):
            for mask in range(1, 1 << q):
                for case in 'free zero unit first last both repeat mixed'.split():
                    yield q, d, mask, case
    yield 4, 6, 15, 'both'
    yield 9, 4, 15, 'mixed'


def supplementary(root):
    # Beyond the cost panel. All nine fibers of a repeated-exponent orbit
    # with a non-prime coefficient, intersected with e4 = 0.
    from itertools import combinations, permutations

    def build(text):
        return json.loads(subprocess.check_output([root/'plain'], input=(text+'\n').encode()))

    f = Field(9)
    nodes = [0, 1, 3, 4]
    fibers = [[] for _ in range(9)]
    for xs in multisets(nodes, 4):
        if 0 not in xs:
            continue
        value = 0
        for exps in set(permutations((0, 1, 2, 2))):
            term = 4
            for x, count in zip(xs, exps):
                for _ in range(count):
                    term = f.m[term][x]
            value = f.a[value][term]
        # Coefficients of the product of four linear factors.
        e = [reduce(lambda a, b: f.a[a][b],
                    (reduce(lambda a, b: f.m[a][b], t, 1) for t in combinations(xs, j)), 0)
             for j in range(5)]
        fibers[value].append(e)
    assert sum(bool(g) for g in fibers) > 1
    for c, pts in enumerate(fibers):
        poly = '2,0,2,1,4' + (f';0,0,0,0,{f.neg[c]}' if c else '')
        verify(f, 4, pts, *build(f'3 1,0 4 4,0,3,1 {poly} 1,1,1,1,1'))
    for case in ['unit', 'free', 'both']:
        f = Field(2)
        nodes = [1] if case == 'free' else [0,1]
        pts = list(f.solutions(nodes, 8, case))
        verify(f, 8, pts, *build(request(f, 2, 8, nodes, case)))
    for bad in ['2 0 0 0', '2 0 1 1,1', '2 0 1 0 0,2',
                '2 0 2 0 0,1,1;1,0,1', '2 0,0 2 0']:
        proc = subprocess.run([root/'plain'], input=(bad+'\n').encode(), capture_output=True)
        assert proc.returncode and not proc.stdout


def run(root):
    supplementary(root)
    fields = {q: Field(q) for q in [2, 3, 4, 9]}
    rows = []
    inputs = []
    for q, d, mask, case in panel():
        nodes = [x for x in range(q) if mask >> x & 1]
        inputs.append(request(fields[q], q, d, nodes, case))
        rows.append((q, d, mask, case, nodes))
    data = ('\n'.join(inputs)+'\n').encode()

    def invoke(name):
        return subprocess.check_output([root/name], input=data).splitlines()

    raw = invoke('plain')
    counted = invoke('counted')
    assert raw == counted[::2] and len(counted) == 2*len(rows)
    with (root/'cases.csv').open('w') as stream:
        out = csv.writer(stream, lineterminator='\n')
        out.writerow('q d mask case n k s rows closure bytes add mul neg inv old_bytes old_add old_mul old_neg old_inv'.split())
        for row, answer, cost in zip(rows, raw, counted[1::2], strict=True):
            q, d, mask, case, nodes = row
            f = fields[q]
            pts = list(f.solutions(nodes, d, case))
            result = verify(f, d, pts, *json.loads(answer))
            counts, old = json.loads(cost)
            assert (old is not None) == (d == 3 and case in ('zero','unit','first','last'))
            comparison = ['']*5
            if old:
                assert verify(f, d, pts, *result[:2], *old[1:]) == result
                comparison = [result[-1]]+old[0]
            out.writerow([*row[:4], *result, *counts, *comparison])


class Checks(unittest.TestCase):
    def test_arity(self):
        if __name__ == '__main__' and len(sys.argv) == 2:
            run(Path(sys.argv[1]))
        for q in (2, 3, 4, 9):
            f = Field(q)
            self.assertEqual(truncated(f, 3, [[0,0,1],[0,0,0],[1,0,0]], 3), 1)
            self.assertEqual(truncated(f, 3, [[0,0,1],[0,0,0],[1,0,0]], 4), 0)


if __name__ == '__main__':
    unittest.main(argv=sys.argv[:1])
