"""Exact single-vertex updates for harmonic measure and boundary flux."""

from boundary_flux import apply, multiply
from characteristic_polynomial import matrices
from harmonic_measure import certify, measure
from principal_complements import cases


def record(lap, key, data):
    m, s = measure(lap, sorted(key))
    certify(lap, key, m, s)
    r = multiply(lap, m)
    flux = apply(r, data)
    energy = sum(x*y for x, y in zip(data, flux, strict=True))
    return m, r, s, flux, energy


def check_update(small, large, j):
    m, r, s, _, e = small
    n, t, u, flux, h = large
    pivot = t[j][j]
    if pivot <= 0:
        raise ArithmeticError("nonpositive pivot")
    # Both differences have a nonzero (j,j) entry. The outer products
    # below give the matching upper bound of one on their ranks.
    if s*n[j][j]-u*m[j][j] != s*u or s*t[j][j]-u*r[j][j] != s*pivot:
        raise ArithmeticError("rank certificate")
    for i, row in enumerate(t):
        if row[j] != t[j][i]:
            raise ArithmeticError("asymmetric response column")
        left, right = s*n[i][j], s*row[j]
        for k, x in enumerate(t[j]):
            if pivot*(s*n[i][k]-u*m[i][k]) != left*x:
                raise ArithmeticError("harmonic measure update")
            if pivot*(s*row[k]-u*r[i][k]) != right*x:
                raise ArithmeticError("response update")
    if pivot*(s*h-u*e) != s*flux[j]**2:
        raise ArithmeticError("energy increment")


def updates(size):
    if size <= 12:
        for subset, _ in cases(size):
            key = frozenset(subset)
            for j in range(size):
                if j not in key:
                    yield key, j
    else:
        yield frozenset({0}), size-1
        yield frozenset(range(0, size, 2)), 1
        yield frozenset(range(size-1)), size-1


def verify(order, d, g, matrix):
    size = len(matrix)
    lap = [[-x for x in row] for row in matrix]
    for i, row in enumerate(lap):
        row[i] += 3*(order-2)
        if sum(row):
            raise ArithmeticError("invalid valency")
    data = [(-1)**i*(2*i+1) for i in range(size)]
    cache = {}
    count = 0
    for small, j in updates(size):
        if not small or j in small:
            raise ValueError("invalid enlargement")
        large = small | {j}
        for key in (small, large):
            if key not in cache:
                cache[key] = record(lap, key, data)
        check_update(cache[small], cache[large], j)
        count += 1
    expected = size*(2**(size-1)-1) if size <= 12 else 3
    if count != expected:
        raise ValueError("incomplete coverage")
    print(f"Q={order} d={d} g={g} N={size} updates={count}")
    return size, count


if __name__ == "__main__":
    results = [verify(*record) for record in matrices()]
    small = sum(n for size, n in results if size <= 12)
    large = sum(n for size, n in results if size > 12)
    if (len(results), small, large) != (116, 242512, 114):
        raise ValueError("unexpected coverage")
    print(f"matrices={len(results)} exhaustive={small} sampled={large} updates={small+large}")
