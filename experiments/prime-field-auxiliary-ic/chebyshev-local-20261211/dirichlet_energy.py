"""Check the Laplacian energy identity and all sampled Dirichlet pivots."""

from math import gcd

from characteristic_polynomial import matrices
from principal_complements import cases


def positive_pivots(rows):
    """Check the signs of successive Schur pivots using positive row scales."""
    a = [row[:] for row in rows]
    for k, row in enumerate(a):
        pivot = row[k]
        if pivot <= 0:
            raise ArithmeticError(("nonpositive pivot", k, pivot))
        tail = row[k+1:]
        for target in a[k+1:]:
            if not target[k]:
                continue
            common = gcd(pivot, target[k])
            f, g = pivot//common, target[k]//common
            values = [f*x - g*y for x, y in zip(target[k+1:], tail, strict=True)]
            divisor = gcd(*values)
            if not divisor:
                raise ArithmeticError("zero residual row")
            target[k] = 0
            target[k+1:] = [v//divisor for v in values]
    return len(a)


def vectors(size):
    # Each pair is a numerator vector and its common positive denominator.
    yield [0] * size, 1
    yield [-5] * size, 3
    yield list(range(size)), 7
    yield [(-1)**i * (i+3) for i in range(size)], 11
    yield [(i*i+5*i+2) % 17 - 8 for i in range(size)], 13
    for j in sorted({0, size//2, size-1}):
        yield [int(i == j) for i in range(size)], 2


def verify(order, d, g, matrix):
    size = len(matrix)
    if any(x < 0 or x != matrix[j][i]
           for i, row in enumerate(matrix) for j, x in enumerate(row)):
        raise ValueError("expected nonnegative symmetric weights")
    lap = [[-x for x in row] for row in matrix]
    for i, row in enumerate(lap):
        row[i] += 3*(order-2)
        if sum(row):
            raise ValueError("unexpected valency")
    energies = sets = pivots = 0
    for v, den in vectors(size):
        # Clear twice the squared denominator in the rational energy identity.
        if den <= 0:
            raise ValueError("invalid denominator")
        image = [sum(x*y for x, y in zip(row, v, strict=True)) for row in lap]
        energy = sum(x*y for x, y in zip(v, image, strict=True))
        edge_sum = sum(w*(v[i]-v[j])**2 for i, row in enumerate(matrix)
                       for j, w in enumerate(row))
        if 2*energy != edge_sum or energy < 0 or (energy == 0) != (len(set(v)) == 1):
            raise ArithmeticError("energy mismatch")
        energies += 1
    for subset, _ in cases(size):
        keep = sorted(set(range(size)).difference(subset))
        pivots += positive_pivots([[lap[i][j] for j in keep] for i in keep])
        sets += 1
    if sets != (2**size-1 if size <= 12 else 4):
        raise ValueError("missing deletions")
    print(f"Q={order} d={d} g={g} N={size} energies={energies} sets={sets} pivots={pivots}")
    return energies, sets, pivots


if __name__ == "__main__":
    checks = [verify(*record) for record in matrices()]
    energies, sets, pivots = map(sum, zip(*checks, strict=True))
    if (len(checks), sets) != (116, 42070):
        raise ValueError("incomplete coverage")
    print(f"matrices={len(checks)} energies={energies} sets={sets} pivots={pivots}")
