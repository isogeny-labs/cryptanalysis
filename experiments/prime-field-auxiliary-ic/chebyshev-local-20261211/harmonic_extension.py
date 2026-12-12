"""Solve rational boundary problems by exact integer elimination."""

from fractions import Fraction
from math import gcd, lcm

from characteristic_polynomial import matrices
from principal_complements import cases


def solve(rows):
    """Solve a positive definite system given its integer augmented rows."""
    for k, row in enumerate(rows):
        pivot = row[k]
        if pivot <= 0:
            raise ArithmeticError("expected a positive pivot")
        tail = row[k+1:]
        for target in rows[k+1:]:
            if not target[k]:
                continue
            common = gcd(pivot, target[k])
            f, g = pivot//common, target[k]//common
            values = [f*x - g*y for x, y in zip(target[k+1:], tail, strict=True)]
            divisor = gcd(*values)
            if not divisor:
                raise ArithmeticError("singular interior system")
            target[k] = 0
            target[k+1:] = [v//divisor for v in values]
    x = [Fraction(0)]*len(rows)
    for k in reversed(range(len(rows))):
        row = rows[k]
        rhs = row[-1] - sum(row[j]*x[j] for j in range(k+1, len(rows)) if row[j])
        x[k] = Fraction(rhs, row[k])
    return x


def apply(lap, x):
    return [sum(a*b for a, b in zip(row, x, strict=True)) for row in lap]


def dot(x, y):
    return sum(a*b for a, b in zip(x, y, strict=True))


def check(lap, boundary, data):
    # Work in sevenths until the common denominator conversion.
    n = len(lap)
    interior = sorted(set(range(n)).difference(boundary))
    system = [[lap[i][j] for j in interior] +
              [-sum(lap[i][b]*data[b] for b in boundary)] for i in interior]
    solution = solve(system)
    factor = lcm(*(x.denominator for x in solution))
    u = [factor*t for t in data]
    for i, val in zip(interior, solution, strict=True):
        u[i] = val.numerator*(factor//val.denominator)
    # All numerators now use the common denominator 7*factor.
    lu = apply(lap, u)
    if any(u[b] != factor*data[b] for b in boundary) or any(lu[i] for i in interior):
        raise ArithmeticError("boundary or harmonicity mismatch")
    if min(u) != min(u[b] for b in boundary) or max(u) != max(u[b] for b in boundary):
        raise ArithmeticError("maximum principle failed")
    delta = [0]*n
    for i in interior:
        delta[i] = (-1)**i * (i+1) * factor
    v = [a+b for a, b in zip(u, delta, strict=True)]
    minimum = dot(u, lu)
    extra = dot(delta, apply(lap, delta))
    trial = dot(v, apply(lap, v))
    if trial != minimum + extra or minimum < 0 or (extra <= 0 if interior else extra != 0):
        raise ArithmeticError("energy decomposition or strictness failed")
    if len(boundary) == 1 and (minimum != 0 or len(set(u)) != 1):
        raise ArithmeticError("singleton extension is not constant")
    return bool(interior)


def verify(order, d, g, matrix):
    size = len(matrix)
    lap = [[-x for x in row] for row in matrix]
    for i, row in enumerate(lap):
        row[i] += 3*(order-2)
        if sum(row):
            raise ArithmeticError("row sum mismatch")
    data = [(-1)**i*(2*i+1) for i in range(size)]
    problems = strict = singles = 0
    for boundary, _ in cases(size):
        strict += check(lap, boundary, data)
        problems += 1
        singles += len(boundary) == 1
    if problems != (2**size - 1 if size <= 12 else 4) or strict != problems-1:
        raise ValueError("incomplete boundary coverage")
    print(f"Q={order} d={d} g={g} N={size} cases={problems} strict={strict} singleton={singles}")
    return problems, strict, singles


if __name__ == "__main__":
    results = [verify(*record) for record in matrices()]
    problems, strict, singles = map(sum, zip(*results, strict=True))
    if (len(results), problems, strict) != (116, 42070, 41954):
        raise ValueError("unexpected coverage")
    print(f"matrices={len(results)} cases={problems} strict={strict} singleton={singles}")
