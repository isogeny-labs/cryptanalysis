"""Minimum auxiliary labels for quadratic span on a split finite algebra."""
from collections import deque
from itertools import combinations, combinations_with_replacement as words
import json
import sys


class Field:
    """Low-first digit codes for F_p[T] / (T^e + h)."""

    def __init__(self, p, h):
        assert 2 <= p <= 256 and all(p % i for i in range(2, p))
        e = len(h)
        assert 0 < e <= 8 and all(0 <= i < p for i in h)
        self.q = p**e
        assert self.q <= 256

        def digits(x):
            return [x // p**i % p for i in range(e)]

        def code(v):
            return sum((x % p)*p**i for i, x in enumerate(v[:e]))

        def product(a, b):
            v = [0]*(2*e-1)
            for i, x in enumerate(a):
                for j, y in enumerate(b):
                    v[i+j] += x*y
            for k in reversed(range(e, len(v))):
                for j, c in enumerate(h):
                    v[k-e+j] -= v[k]*c
            return code(v)

        v = list(map(digits, range(self.q)))
        self.add = [[code([x+y for x, y in zip(a, b)]) for b in v] for a in v]
        self.mul = [[product(a, b) for b in v] for a in v]
        self.inv = [0]+[row.index(1) for row in self.mul[1:]]
        self.neg = [row.index(0) for row in self.add]

    def axpy(self, v, c, w):
        if c:
            m = self.mul[c]
            for i, x in enumerate(w):
                if x:
                    v[i] = self.add[v[i]][m[x]]


class Span:
    """Keep normalized rows together with their original expansions."""

    def __init__(self, f, width):
        self.f = f
        self.width = width
        self.pivots = {}
        self.keys = []

    def insert(self, key, vector, probe=False):
        # Return the unique expansion if dependent, else optionally insert.
        f = self.f
        v = list(vector)
        c = [0]*self.width
        for j, (row, coeff) in self.pivots.items():
            x = v[j]
            f.axpy(v, f.neg[x], row)
            f.axpy(c, x, coeff)
        j = next((j for j, x in enumerate(v) if x), None)
        if j is None:
            return {i: x for i, x in zip(self.keys, c) if x}
        if not probe:
            scale = f.inv[v[j]]
            c = [f.mul[f.neg[scale]][x] for x in c]
            c[len(self.keys)] = scale
            self.keys.append(key)
            self.pivots[j] = ([f.mul[scale][x] for x in v], c)
        return None


def partition(f, affine, quad, a):
    """Shortest exchange paths for one quadratic and a affine row blocks."""
    n = len(quad)
    blocks = [[] for _ in range(a+1)]
    free = set(range(n))
    capacity = a*(a-1)//2 + (a if f.q > 2 else 0)
    matrices = [quad]+[affine]*a
    while len(free) > capacity:
        spans = []
        for group, rows in zip(blocks, matrices):
            span = Span(f, len(rows[0]))
            for i in group:
                if span.insert(i, rows[i]) is not None:
                    raise ArithmeticError("dependent exchange")
            spans.append(span)
        queue = deque(sorted(free))
        pred = dict.fromkeys(queue)
        while queue:
            i = queue.popleft()
            for b, span in enumerate(spans):
                if i in blocks[b]:
                    continue
                expansion = span.insert(i, matrices[b][i], probe=True)
                if expansion is None:
                    # Insert into the terminal block, then reverse the path.
                    blocks[b].append(i)
                    while pred[i] is not None:
                        prev, b = pred[i]
                        blocks[b].remove(i)
                        blocks[b].append(prev)
                        i = prev
                    free.remove(i)
                    break
                for j in expansion:
                    if j not in pred:
                        pred[j] = (i, b)
                        queue.append(j)
            else:
                continue
            break
        else:
            return None, sorted(pred)
    return blocks, sorted(free)


def optimal(f, d, pts):
    affine = [[1, *x] for x in pts]
    quad = [v+[f.mul[x][y] for x, y in words(v[1:], 2)] for v in affine]
    witness = []
    for a in range(len(pts)+1):
        groups, extra = partition(f, affine, quad, a)
        if groups is None:
            witness = extra
            continue
        labels = [[0]*a for _ in pts]
        for j, group in enumerate(groups[1:]):
            for i in group:
                labels[i][j] = 1
        pairs = list(combinations(range(a), 2))
        if f.q > 2:
            pairs.extend((j, j) for j in range(a))
        for i, (j, k) in zip(extra, pairs):
            labels[i][j] = 1
            labels[i][k] = 2 if j == k else 1
        return a, labels, witness
    raise ArithmeticError("partition failed")


def construct(f, d, pts, force_three=False):
    if d < 1 or any(len(x) != d or any(not 0 <= z < f.q for z in x) for x in pts):
        raise ValueError("expected positive dimension and valid coordinate codes")
    if len(set(map(tuple, pts))) != len(pts):
        raise ValueError("duplicate tuple")
    n = len(pts)
    a, labels, witness = optimal(f, d, pts)
    coords = [list(x)+y for x, y in zip(pts, labels)]
    m = d+a

    def evaluation(t):
        v = [1]*n
        for j in t:
            v = [f.mul[x][y[j]] for x, y in zip(v, coords)]
        return v

    affine = [()]+[(i,) for i in range(m)]
    pairs = list(words(range(m), 2))
    basis = Span(f, n)
    missing = {}
    for t in affine+pairs:
        c = basis.insert(t, evaluation(t))
        if c is not None:
            missing[t] = c
    assert len(basis.keys) == n
    kept = [t for t in basis.keys if len(t) == 2]
    pure = force_three and not kept
    tails = affine+(pairs if pure else kept)
    pos = {t: i for i, t in enumerate(tails)}
    rows = []

    def emit(t, coeff):
        r = [0]*len(tails)
        for b, x in coeff.items():
            r[pos[b]] = x
        rows.append((t, r))

    if not pure:
        for t in pairs:
            if t in missing:
                emit(t, missing[t])
    if kept or pure:
        for t in words(range(m), 3):
            if pure or all(pair in pos for pair in combinations(t, 2)):
                emit(t, basis.insert(t, evaluation(t), probe=True))
    # A second copy of one head encodes each otherwise missing relation.
    for t, c in missing.items():
        if len(t) < 2 or pure:
            head, r = rows[0]
            r = r.copy()
            r[pos[t]] = f.add[r[pos[t]]][1]
            for b, x in c.items():
                r[pos[b]] = f.add[r[pos[b]]][f.neg[x]]
            rows.append((head, r))
    return dict(a=a, labels=labels, obstruction=witness, tails=tails,
                rows=rows, regularity=3 if pure or kept else 2)


if __name__ == '__main__':
    for line in sys.stdin:
        request = json.loads(line)
        field = Field(request['p'], request['h'])
        print(json.dumps(construct(field, request['d'], request['points'],
                                   request.get('force_three', False))))
