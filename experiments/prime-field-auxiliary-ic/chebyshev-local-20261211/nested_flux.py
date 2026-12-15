"""Verify the response comparison on strict pairs of nested boundaries."""

from math import lcm

from boundary_flux import apply, multiply
from characteristic_polynomial import matrices
from harmonic_measure import certify, measure
from principal_complements import cases


def difference(big, small, a, b):
    return [[a*x-b*y for x, y in zip(r, s, strict=True)]
            for r, s in zip(big, small, strict=True)]


def check_pair(lap, small, large, added):
    m, r, s, extension = small
    n, t, u, _ = large
    # The smaller response has denominator s, the larger one u.
    expected = [[u*x for x in row] for row in r]
    if multiply(t, m) != expected or multiply(zip(*m, strict=True), t) != expected:
        raise ArithmeticError("mixed response product")
    scale = lcm(s, u)
    a, b = scale//u, scale//s
    delta = difference(n, m, a, b)
    gap = difference(t, r, a, b)
    gram = multiply(zip(*delta, strict=True), multiply(lap, delta))
    for row, target in zip(gram, gap, strict=True):
        if any(x != scale*y for x, y in zip(row, target, strict=True)):
            raise ArithmeticError("comparison factorization")

    # A column gives the action on the corresponding coordinate vector.
    j = min(added)
    if gap[j][j] <= 0 or not any(row[j] for row in delta) or not any(t[i][j] for i in added):
        raise ArithmeticError("strict witness")

    # A scaled harmonic extension from the smaller boundary gives equality.
    if any(apply(delta, extension)):
        raise ArithmeticError("extensions differ on equality input")
    if any(apply([t[i] for i in added], extension)):
        raise ArithmeticError("nonzero new flux on equality input")
    if sum(x*y for x, y in zip(extension, apply(gap, extension), strict=True)):
        raise ArithmeticError("nonzero energy difference on equality input")


def verify(order, d, g, matrix):
    size = len(matrix)
    lap = [[-x for x in row] for row in matrix]
    for i, row in enumerate(lap):
        row[i] += 3*(order-2)
        if sum(row):
            raise ArithmeticError("invalid valency")
    data = [(-1)**i*(2*i+1) for i in range(size)]
    cache = {}
    for subset, _ in cases(size):
        key = frozenset(subset)
        m, s = measure(lap, subset)
        certify(lap, key, m, s)
        cache[key] = m, multiply(lap, m), s, apply(m, data)

    pairs = 0
    for key, small in cache.items():
        if size <= 12:
            larger = (key | {i} for i in range(size) if i not in key)
        else:
            larger = (other for other in cache if key < other)
        for other in larger:
            check_pair(lap, small, cache[other], other-key)
            pairs += 1
    if size <= 12 and pairs != size*(2**(size-1)-1):
        raise ValueError("incomplete one-vertex coverage")
    print(f"Q={order} d={d} g={g} N={size} sets={len(cache)} nested={pairs}")
    return len(cache), pairs


if __name__ == "__main__":
    results = [verify(*record) for record in matrices()]
    sets, nested = map(sum, zip(*results, strict=True))
    if (len(results), sets, nested) != (116, 42070, 242705):
        raise ValueError("unexpected test coverage")
    print(f"matrices={len(results)} sets={sets} nested={nested} strict={nested} equal={nested}")
