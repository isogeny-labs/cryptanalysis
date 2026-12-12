"""Compute harmonic measures from the interior equations and check nested products."""

from math import gcd

from characteristic_polynomial import matrices
from principal_complements import cases


def measure(lap, boundary):
    """Eliminate all boundary right-hand sides together and normalize each row."""
    n = len(lap)
    inside = sorted(set(range(n)).difference(boundary))
    k = len(inside)
    rows = [[lap[i][j] for j in inside] + [-lap[i][b] for b in boundary] for i in inside]
    for i in range(k):
        pivot = rows[i][i]
        if pivot <= 0:
            raise ArithmeticError("nonpositive interior pivot")
        tail = rows[i][i+1:]
        for t, row in enumerate(rows):
            if t == i or not row[i]:
                continue
            common = gcd(pivot, row[i])
            f, g = pivot//common, row[i]//common
            # Entries before i vanish except for an earlier row's own pivot.
            if t < i:
                row[t] *= f
            values = [f*x-g*y for x, y in zip(row[i+1:], tail, strict=True)]
            divisor = gcd(row[t] if t < i else 0, *values)
            if not divisor:
                raise ArithmeticError("zero equation")
            if t < i:
                row[t] //= divisor
            row[i] = 0
            row[i+1:] = [x//divisor for x in values]
    scale = 1
    for t, row in enumerate(rows):
        scale = scale//gcd(scale, row[t])*row[t]
    m = [[0]*n for _ in range(n)]
    for b in boundary:
        m[b][b] = scale
    for t, i in enumerate(inside):
        for b, x in zip(boundary, rows[t][k:], strict=True):
            m[i][b] = x*(scale//rows[t][t])
    return m, scale


def certify(lap, boundary, m, scale):
    """An identity minor and zero outside columns certify the rank exactly."""
    n = len(lap)
    if scale <= 0 or sum(m[i][i] for i in range(n)) != scale*len(boundary):
        raise ArithmeticError("trace mismatch")
    for i, row in enumerate(m):
        if min(row) < 0 or sum(row) != scale:
            raise ArithmeticError("invalid probability row")
        if any(x and j not in boundary for j, x in enumerate(row)):
            raise ArithmeticError("column outside boundary")
        if i in boundary:
            if row[i] != scale:
                raise ArithmeticError("boundary row not fixed")
        else:
            nz = [(j, x) for j, x in enumerate(lap[i]) if x]
            for b in boundary:
                if sum(x*m[j][b] for j, x in nz):
                    raise ArithmeticError("nonzero interior residual")


def check_product(left, right, expected):
    a, s = left
    b, t = right
    c, u = expected
    nonzero = [[(j, x) for j, x in enumerate(row) if x] for row in b]
    for i, row in enumerate(a):
        product = [0]*len(a)
        for k, x in enumerate(row):
            if x:
                for j, y in nonzero[k]:
                    product[j] += x*y
        if any(u*x != s*t*y for x, y in zip(product, c[i], strict=True)):
            raise ArithmeticError("nested projection failed")


def verify(order, d, g, matrix):
    n = len(matrix)
    lap = [[-x for x in row] for row in matrix]
    for i, row in enumerate(lap):
        row[i] += 3*(order-2)
        if sum(row):
            raise ArithmeticError("invalid valency")
    cache = {}
    for subset, _ in cases(n):
        key = frozenset(subset)
        data = measure(lap, subset)
        certify(lap, key, *data)
        check_product(data, data, data)
        cache[key] = data
    nested = 0
    for subset, small in cache.items():
        if n <= 12:
            supersets = (subset | {j} for j in range(n) if j not in subset)
        else:
            supersets = (other for other in cache if subset < other)
        for superset in supersets:
            large = cache[superset]
            check_product(small, large, small)
            check_product(large, small, small)
            nested += 1
    if n <= 12 and nested != n*(2**(n-1)-1):
        raise ValueError("incomplete nested coverage")
    print(f"Q={order} d={d} g={g} N={n} sets={len(cache)} nested={nested}")
    return len(cache), nested


if __name__ == "__main__":
    results = [verify(*record) for record in matrices()]
    sets, nested = map(sum, zip(*results, strict=True))
    if (len(results), sets) != (116, 42070):
        raise ValueError("unexpected matrix or boundary count")
    print(f"matrices={len(results)} sets={sets} nested={nested}")
