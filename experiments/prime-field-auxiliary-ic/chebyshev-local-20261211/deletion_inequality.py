"""Test the local determinant square and the inequality for overlapping sets."""

from itertools import combinations

from boundary_flux import multiply
from characteristic_polynomial import matrices
from harmonic_measure import certify, measure
from principal_complements import cases, determinant


def additions(n):
    if n <= 12:
        for subset, _ in cases(n):
            key = frozenset(subset)
            for i, j in combinations((k for k in range(n) if k not in key), 2):
                yield key, i, j
    else:
        yield frozenset(range(n-2)), n-2, n-1
        yield frozenset(range(0, n, 2)), 1, 3
        yield frozenset(range(1, n-3)), 0, n-1


def verify(order, d, g, matrix):
    n = len(matrix)
    lap = [[-x for x in row] for row in matrix]
    for i, row in enumerate(lap):
        row[i] += 3*(order-2)
        if sum(row):
            raise ArithmeticError("invalid valency")
    vertices = frozenset(range(n))
    minors, responses = {}, {}

    def minor(key):
        if key not in minors:
            keep = sorted(vertices-key)
            minors[key] = determinant([[lap[i][j] for j in keep] for i in keep])
            if minors[key] <= 0:
                raise ArithmeticError("nonpositive minor")
        return minors[key]

    def response(key):
        if key not in responses:
            m, s = measure(lap, sorted(key))
            certify(lap, key, m, s)
            responses[key] = multiply(lap, m), s
        return responses[key]

    total = equal = overlap = 0
    for key, i, j in additions(n):
        if not key or i in key or j in key or i == j:
            raise ValueError("invalid two-vertex addition")
        a, b = key | {i}, key | {j}
        both = a | b
        r, s = response(both)
        x, t = response(a)
        y, u = response(b)
        if x[i][i]*s > r[i][i]*t or y[j][j]*s > r[j][j]*u:
            raise ArithmeticError("pivot decreased")
        gap = minor(a)*minor(b)-minor(key)*minor(both)
        if gap*s*s != (minor(both)*r[i][j])**2:
            raise ArithmeticError("determinant square")
        if (gap == 0) != (r[i][j] == 0):
            raise ArithmeticError("zero flux criterion")
        total += 1
        equal += gap == 0
    expected = (n*(n-1)//2*(2**(n-2)-1) if n >= 3 else 0) if n <= 12 else 3
    if total != expected:
        raise ValueError("incomplete local enumeration")

    if n >= 3:
        # Keep a common vertex and split the remaining indices by parity.
        a = frozenset(range(0, n, 2))
        b = frozenset(range(1, n, 2)) | {0}
        if minor(a)*minor(b) < minor(a & b)*minor(a | b):
            raise ArithmeticError("overlap inequality")
        overlap += 1
        if n >= 6:
            # Leave a vertex outside the union and at least two in each difference.
            a = vertices-{1, 2, n-1}
            b = vertices-{3, 4, n-1}
            if minor(a)*minor(b) < minor(a & b)*minor(a | b):
                raise ArithmeticError("proper union inequality")
            overlap += 1
    print(f"Q={order} d={d} g={g} N={n} pairs={total} equal={equal} overlap={overlap}")
    return total, equal, overlap


if __name__ == "__main__":
    results = [verify(*record) for record in matrices()]
    total, equal, overlap = map(sum, zip(*results, strict=True))
    if (len(results), total, overlap) != (116, 649401, 146):
        raise ValueError("unexpected test coverage")
    print(f"matrices={len(results)} pairs={total} equal={equal} overlap={overlap}")
