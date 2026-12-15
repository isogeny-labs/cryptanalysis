"""Check response pivots by determinants, pinned solves and ordered products."""

from fractions import Fraction

from characteristic_polynomial import matrices
from harmonic_measure import certify, measure
from principal_complements import determinant
from single_flux import updates


def verify(order, d, g, matrix):
    n = len(matrix)
    lap = [[-x for x in row] for row in matrix]
    for i, row in enumerate(lap):
        row[i] += 3*(order-2)
        if sum(row):
            raise ArithmeticError("invalid valency")
    vertices = frozenset(range(n))
    minors, lifts = {}, {}

    def minor(key):
        if key not in minors:
            keep = sorted(vertices-key)
            minors[key] = determinant([[lap[i][j] for j in keep] for i in keep])
            if minors[key] <= 0:
                raise ArithmeticError("nonpositive deletion determinant")
        return minors[key]

    def pivot(key, j):
        if not key or j in key:
            raise ValueError("invalid single step")
        new = key | {j}
        if new not in lifts:
            m, s = measure(lap, sorted(new))
            certify(lap, new, m, s)
            lifts[new] = m, s
        m, s = lifts[new]
        col = [row[j] for row in m]
        p = sum(x*y for x, y in zip(lap[j], col, strict=True))
        if p <= 0 or s*minor(key) != p*minor(new):
            raise ArithmeticError("pivot determinant identity")
        # The S-pinned matrix has nonzero determinant. A direct residual
        # check uniquely certifies col/p as its j-th inverse column.
        if col[j] != s:
            raise ArithmeticError("inverse diagonal")
        for i, row in enumerate(lap):
            value = col[i] if i in key else sum(x*y for x, y in zip(row, col, strict=True))
            if value != (p if i == j else 0):
                raise ArithmeticError("pinned inverse column")
        return Fraction(p, s)

    steps = 0
    for key, j in updates(n):
        pivot(key, j)
        steps += 1

    paths = 0
    if n >= 3:
        # Use the last six vertices, or all but the first for short paths.
        suffix = tuple(range(max(1, n-6), n))
        start = vertices.difference(suffix)
        results = []
        for sequence in (suffix, suffix[::-1]):
            key = start
            product = Fraction(1)
            for j in sequence:
                product *= pivot(key, j)
                key = key | {j}
                if product*minor(key) != minor(start):
                    raise ArithmeticError("path prefix determinant ratio")
            if key != vertices or product != minor(start):
                raise ArithmeticError("full path product")
            results.append(product)
            paths += 1
        if results[0] != results[1]:
            raise ArithmeticError("insertion order")
    print(f"Q={order} d={d} g={g} N={n} updates={steps} paths={paths}")
    return steps, paths


if __name__ == "__main__":
    results = [verify(*record) for record in matrices()]
    steps, paths = map(sum, zip(*results, strict=True))
    if (len(results), steps, paths) != (116, 242626, 180):
        raise ValueError("unexpected test coverage")
    print(f"matrices={len(results)} updates={steps} paths={paths}")
