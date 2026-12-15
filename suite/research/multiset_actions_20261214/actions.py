"""Coefficient-only search. No point enumeration, labels or dimension hints."""
import hashlib
from itertools import combinations_with_replacement as words
import json
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent.parent/'multiset_cubic_20261214'))
from cubic import Field, Span


def unit(n, i):
    return [int(j == i) for j in range(n)]


def bound(q, n, ranks):
    # Coefficients convolved with 1+z+...+z^(q-1) per new coordinate.
    for a in range(n+1):
        if ranks[-1] >= n:
            return a
        ranks = [sum(ranks[max(0, j-q+1):j+1]) for j in range(len(ranks))]
    raise ArithmeticError("missing constant")


class Algebra:
    def __init__(self, data):
        self.f = Field(data['p'], data.get('h', [0]))
        self.basis = [tuple(t) for t in data['basis']]
        self.actions = data['actions']
        self.n = n = len(self.basis)
        self.d = d = len(self.actions)
        assert d and (not n or self.basis[0] == ())
        assert len(set(self.basis)) == n
        assert self.basis == sorted(self.basis, key=lambda t: (len(t), t))
        assert all(len(mat) == n and all(len(row) == n for row in mat)
                   for mat in self.actions)
        assert all(0 <= x < self.f.q for mat in self.actions for row in mat for x in row)
        self.k = sum(len(t) <= 1 for t in self.basis)
        idx = {t: i for i, t in enumerate(self.basis)}
        self.parent = [(idx[t[:-1]], t[-1]) for t in self.basis[1:]]
        for i, (j, x) in enumerate(self.parent, 1):
            assert self.actions[x][j] == unit(n, i)

    def certificate(self, D, restriction):
        # In A/(x_i), add the multiplication image first, then filter the
        # quotient by the old monomial basis in order of increasing degree.
        span = Span(self.f, self.n)
        probes = 0
        if restriction is not None:
            for i, row in enumerate(self.actions[restriction]):
                span.insert(('image', i), row)
                probes += 1
        offset = len(span.keys)
        ranks = []
        i = 0
        for degree in range(D):
            while i < self.n and len(self.basis[i]) <= degree:
                span.insert(i, unit(self.n, i))
                probes += 1
                i += 1
            ranks.append(len(span.keys)-offset)
        n = self.n-offset
        return dict(restriction=restriction, n=n, ranks=ranks, probes=probes,
                    lower=bound(self.f.q, n, ranks))

    def candidates(self, D, a):
        # Work modulo the affine span, already present in the graph.
        width = self.n-self.k
        yield [unit(width, i) for i in range(a)]
        if a and a < width:
            for seed in range(16):
                key = f"multiset:{self.f.q}:{self.n}:{D}:{a}:{seed}"
                buf = hashlib.shake_256(key.encode('ascii')).digest(width*a)
                yield [[x % self.f.q for x in buf[j:j+width]]
                       for j in range(0, len(buf), width)]

    def search(self, D, restrictions=(), dense=True):
        if D < 2:
            raise ValueError("budget must be at least two")
        certs = [self.certificate(D, x) for x in (None, *restrictions)]
        lower = max(c['lower'] for c in certs)
        trials = []
        for a in range(lower, self.n-self.k+1):
            for i, defs in enumerate(self.candidates(D, a)):
                if i and not dense:
                    break
                cost = dict(a=a, trial=i, build=0, products=0, probes=0)
                trials.append(cost)
                result = self.attempt(D, defs, cost)
                if result is not None:
                    return dict(budget=D, a=a, lower=lower, optimal=(a == lower),
                                certificates=certs, trials=trials, definitions=defs, **result)
        raise ArithmeticError("affine completion failed")

    def attempt(self, D, defs, cost):
        f, n = self.f, self.n

        def apply(v, mat, key):
            cost[key] += 1
            out = [0]*n
            for x, row in zip(v, mat, strict=True):
                f.axpy(out, x, row)
            return out

        # Row i of multiplication by y equals b_i*y. Use b_i=b_j*x_l.
        ops = self.actions.copy()
        for coeff in defs:
            op = [[0]*self.k+coeff]
            for j, x in self.parent:
                op.append(apply(op[j], self.actions[x], 'build'))
            ops.append(op)
        m = len(ops)
        span = Span(f, n)
        affine = [()]+[(i,) for i in range(m)]
        dependent, relations = [], []
        vectors = {(): unit(n, 0)}
        for t in affine:
            if t:
                vectors[t] = apply(vectors[()], ops[t[0]], 'products')
            c = span.insert(t, vectors[t])
            cost['probes'] += 1
            if c is not None:
                dependent.append((t, c))
        prev = set(affine[1:])
        for j in range(2, D+1):
            if j == D and len(span.keys) != n:
                break
            current = set()
            for t in words(range(m), j):
                if any(t[:i]+t[i+1:] not in prev for i in range(j)):
                    continue
                v = apply(vectors[t[:-1]], ops[t[-1]], 'products')
                c = span.insert(t, v)
                cost['probes'] += 1
                if c is None:
                    current.add(t)
                    vectors[t] = v
                else:
                    relations.append((t, c))
            if not current:
                break
            prev = current
        cost['rank'] = len(span.keys)
        if len(span.keys) < n:
            return None
        tails = affine+[t for t in span.keys if len(t) > 1]
        index = {t: i for i, t in enumerate(tails)}
        rows = []
        for t, coeff in relations:
            r = [0]*len(tails)
            for u, x in coeff.items():
                r[index[u]] = x
            rows.append((t, r))
        for t, coeff in dependent:
            head, r = rows[0]
            assert len(head) == 2
            r = r.copy()
            r[index[t]] = f.add[r[index[t]]][1]
            for u, x in coeff.items():
                r[index[u]] = f.add[r[index[u]]][f.neg[x]]
            rows.append((head, r))
        return dict(tails=tails, rows=rows, regularity=1+max(map(len, tails)))


def main():
    # One input per coefficient quotient. Keep all reference data in audit.py.
    for line in sys.stdin:
        data = json.loads(line)
        algebra = Algebra(data)
        results = [algebra.search(D, data.get('restrictions', []))
                   for D in data.get('budgets', range(2, 8))]
        print(json.dumps(results, separators=(',', ':')))


if __name__ == '__main__':
    main()
