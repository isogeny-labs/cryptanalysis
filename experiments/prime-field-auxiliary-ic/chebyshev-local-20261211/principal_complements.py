"""Check principal complements against grounded response determinants."""

from itertools import combinations
from math import gcd

from characteristic_polynomial import divide, matrices
from green_matrix import green
from laplacian_cofactors import bareiss


def determinant(rows):
    """Use exact row operations, removing common factors on large inputs."""
    if len(rows) <= 12:
        return bareiss(rows)
    a = [row[:] for row in rows]
    numerator = denominator = 1
    for k, row in enumerate(a):
        if not row[k]:
            swap = next((i for i in range(k+1, len(a)) if a[i][k]), None)
            if swap is None:
                return 0
            a[k], a[swap] = a[swap], row
            row = a[k]
            numerator = -numerator
        pivot = row[k]
        numerator *= pivot
        tail = row[k+1:]
        for i in range(k+1, len(a)):
            target = a[i]
            if not target[k]:
                continue
            common = gcd(pivot, target[k])
            f, g = pivot//common, target[k]//common
            values = [f*x-g*y for x, y in zip(target[k+1:], tail, strict=True)]
            divisor = gcd(*values)
            if not divisor:
                return 0
            target[k] = 0
            target[k+1:] = [v//divisor for v in values]
            numerator *= divisor
            denominator *= f
        common = gcd(numerator, denominator)
        numerator //= common
        denominator //= common
    return divide(numerator, denominator)


def cases(n):
    if n <= 12:
        for length in range(1, n+1):
            for subset in combinations(range(n), length):
                yield subset, subset
    else:
        for subset in [(0,), (0, n-1), tuple(range(0, n, 2)), tuple(range(n))]:
            yield subset, tuple(dict.fromkeys((subset[0], subset[-1])))


def verify(order, d, g, matrix):
    n = len(matrix)
    lap = [[-x for x in row] for row in matrix]
    for i, row in enumerate(lap):
        row[i] -= sum(row)
    tau = determinant([row[1:] for row in lap[1:]])
    if tau <= 0:
        raise ArithmeticError("invalid cofactor")
    num, den = green(matrix)
    common = gcd(den, *(x for row in num for x in row))
    num = [[divide(x, common) for x in row] for row in num]
    den = divide(den, common)
    sets = grounds = 0
    for subset, anchors in cases(n):
        keep = sorted(set(range(n)).difference(subset))
        actual = determinant([[lap[i][j] for j in keep] for i in keep])
        if actual <= 0:
            raise ArithmeticError("nonpositive principal minor")
        for b in anchors:
            rest = [i for i in subset if i != b]
            response = [[num[i][j] - num[i][b] - num[b][j] + num[b][b]
                         for j in rest] for i in rest]
            if tau*determinant(response) != actual*den**len(rest):
                raise ArithmeticError((order, d, g, n, subset, b))
            grounds += 1
        sets += 1
    expected = (2**n - 1, n*2**(n-1)) if n <= 12 else (4, 7)
    if (sets, grounds) != expected:
        raise ValueError("incomplete collection")
    print(f"Q={order} d={d} g={g} N={n} subsets={sets} grounds={grounds}")
    return sets, grounds


if __name__ == "__main__":
    checks = [verify(*record) for record in matrices()]
    sets, grounds = map(sum, zip(*checks, strict=True))
    if (len(checks), sets, grounds) != (116, 42070, 243120):
        raise ValueError("unexpected coverage")
    print(f"matrices={len(checks)} subsets={sets} grounds={grounds}")
