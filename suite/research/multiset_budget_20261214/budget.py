"""Optimal auxiliary count at any top-form regularity budget, given the tuples."""
from collections import deque
from itertools import combinations_with_replacement as words
import json
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent.parent/'multiset_cubic_20261214'))
from cubic import Field, Span


def column(f, pts, word):
    v = [1]*len(pts)
    for j in word:
        v = [f.mul[c][x[j]] for c, x in zip(v, pts)]
    return v


def reduced(m, degree, q):
    for t in words(range(m), degree):
        if degree < q or all(t[i] != t[i+q-1] for i in range(degree-q+1)):
            yield t


def features(f, d, pts, limit):
    """Nested column bases on P preserve all restriction ranks."""
    span = Span(f, len(pts))
    rows = [[] for _ in pts]
    for j in range(limit+1):
        for t in reduced(d, j, f.q):
            v = column(f, pts, t)
            if span.insert(t, v) is None:
                for row, x in zip(rows, v):
                    row.append(x)
        yield [row.copy() for row in rows]
        if len(span.keys) == len(pts):
            return


def augment(f, matrices, n):
    """Either cover every row or return a reached set violating the bound."""
    groups = [[] for _ in matrices]
    spans = [Span(f, len(mat[0])) for mat in matrices]
    free = set(range(n))
    while free:
        queue = deque(sorted(free))
        pred = dict.fromkeys(queue)
        end = None
        while queue and end is None:
            i = queue.popleft()
            for b, span in enumerate(spans):
                if i in groups[b]:
                    continue
                c = span.insert(i, matrices[b][i], probe=True)
                if c is None:
                    end = (i, b)
                    break
                for j in c:
                    if j not in pred:
                        pred[j] = (i, b)
                        queue.append(j)
        if end is None:
            return None, sorted(pred)
        i, b = end
        groups[b].append(i)
        changed = {b}
        while pred[i] is not None:
            prev, b = pred[i]
            groups[b].remove(i)
            groups[b].append(prev)
            changed.add(b)
            i = prev
        free.remove(i)
        for b in changed:
            spans[b] = Span(f, len(matrices[b][0]))
            for j in groups[b]:
                if spans[b].insert(j, matrices[b][j]) is not None:
                    raise ArithmeticError("dependent exchange")
    return groups, []


def optimize(f, d, pts, limit):
    n = len(pts)
    if n == 0:
        return 0, [], [], 0
    ranks = list(features(f, d, pts, limit))
    if len(ranks[-1][0]) == n:
        return 0, [[] for _ in pts], [], len(ranks)-1
    witness = list(range(n))
    for a in range(1, n+1):
        blocks = [t for j in range(min(limit, a*(f.q-1))+1)
                  for t in reduced(a, j, f.q)]
        matrices = [ranks[limit-len(t)] for t in blocks]
        if sum(len(mat[0]) for mat in matrices) < n:
            witness = list(range(n))
            continue
        groups, reached = augment(f, matrices, n)
        if groups is None:
            witness = reached
            continue
        labels = [[0]*a for _ in pts]
        for t, group in zip(blocks, groups):
            for i in group:
                for j in t:
                    labels[i][j] += 1  # integer code of the Newton node
        return a, labels, witness, limit
    raise ArithmeticError("no partition")


def emit(f, m, pts, limit):
    """Reduce only minimal missing monomials from degree two onward."""
    basis = Span(f, len(pts))
    affine = [()]+[(i,) for i in range(m)]
    dependent = []
    for t in affine:
        c = basis.insert(t, column(f, pts, t))
        if c is not None:
            dependent.append((t, c))
    previous = set(affine[1:])
    relations = []
    for j in range(2, max(1, limit)+2):
        current = set()
        for t in words(range(m), j):
            if any(t[:i]+t[i+1:] not in previous for i in range(j)):
                continue
            c = basis.insert(t, column(f, pts, t))
            if c is None:
                current.add(t)
            else:
                relations.append((t, c))
        if not current:
            break
        previous = current
    else:
        raise ArithmeticError("span not saturated at requested budget")
    if len(basis.keys) != len(pts):
        raise ArithmeticError("incomplete basis")
    tails = affine+[t for t in basis.keys if len(t) >= 2]
    index = {t: i for i, t in enumerate(tails)}
    rows = []
    for t, c in relations:
        row = [0]*len(tails)
        for u, x in c.items():
            row[index[u]] = x
        rows.append((t, row))
    for t, c in dependent:
        head, row = rows[0]
        assert len(head) == 2
        row = row.copy()
        row[index[t]] = f.add[row[index[t]]][1]
        for u, x in c.items():
            row[index[u]] = f.add[row[index[u]]][f.neg[x]]
        rows.append((head, row))
    return tails, rows, 1+max(map(len, tails))


def construct(f, d, pts, budget):
    if budget < 2 or d < 1 or any(len(x) != d or any(not 0 <= v < f.q for v in x)
                                   for x in pts):
        raise ValueError("invalid budget, dimension or coordinate")
    if len(set(map(tuple, pts))) != len(pts):
        raise ValueError("duplicate tuple")
    a, labels, witness, limit = optimize(f, d, pts, budget-1)
    lifted = [list(x)+y for x, y in zip(pts, labels)]
    tails, rows, degree = emit(f, d+a, lifted, limit)
    return dict(a=a, labels=labels, obstruction=witness, tails=tails,
                rows=rows, regularity=degree)


if __name__ == '__main__':
    for line in sys.stdin:
        job = json.loads(line)
        print(json.dumps(construct(Field(job['p'], job['h']), job['d'],
                                   job['points'], job['budget'])))
