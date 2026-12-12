"""Compute rational Green matrices by grounding one vertex and centering."""

from characteristic_polynomial import matrices


def sparse(matrix):
    return [[(j, x) for j, x in enumerate(row) if x] for row in matrix]


def multiply(rows, flat):
    """Multiply a sparse square matrix by a row-major dense square matrix."""
    n = len(rows)
    result = [0] * (n*n)
    for i, row in enumerate(rows):
        for j, x in row:
            for t in range(n):
                result[i*n+t] += x * flat[j*n+t]
    return result


def combine(a, x, b, y):
    return [a*u - b*v for u, v in zip(x, y, strict=True)]


def inverse(matrix):
    """Recover B and c with A B = c I by reducing powers of A over the integers."""
    n = len(matrix)
    if not n:
        return [], 1
    rows = sparse(matrix)
    identity = [int(i == j) for i in range(n) for j in range(n)]
    # Each basis row represents the residual R = A X - c I.
    basis = [(0, identity, [0]*(n*n), -1)]
    power = identity
    for _ in range(n):
        x, scale = power, 0
        power = multiply(rows, power)
        residual = power
        for pivot, old, y, d in basis:
            a, b = old[pivot], residual[pivot]
            if b:
                residual = combine(a, residual, b, old)
                x = combine(a, x, b, y)
                scale = a*scale - b*d
        pivot = next((j for j, t in enumerate(residual) if t), None)
        if pivot is None:
            if not scale or multiply(rows, x) != [scale*t for t in identity]:
                raise ArithmeticError("grounded inverse certificate failed")
            if scale < 0:
                return [-v for v in x], -scale
            return x, scale
        basis.append((pivot, residual, x, scale))
    raise ArithmeticError("Cayley-Hamilton bound exceeded")


def green(matrix):
    """Input consists only of graph entries. Return a numerator and denominator."""
    size = len(matrix)
    lap = [[-x for x in row] for row in matrix]
    for i, row in enumerate(lap):
        row[i] -= sum(row)
    if any(lap[i][j] != lap[j][i] for i in range(size) for j in range(size)):
        raise ValueError("asymmetric Laplacian")

    # Ground the last vertex, then embed the inverse with zero last row and column.
    width = size-1
    flat, scale = inverse([row[:-1] for row in lap[:-1]])
    b = [flat[i*width:(i+1)*width] + [0] for i in range(width)] + [[0]*size]
    sums = list(map(sum, b))
    total = sum(sums)
    den = size*size*scale
    num = [[size*size*b[i][j] - size*(sums[i]+sums[j]) + total
            for j in range(size)] for i in range(size)]
    if any(map(sum, num)) or any(num[i][j] != num[j][i]
                                 for i in range(size) for j in range(size)):
        raise ArithmeticError("centering or symmetry failed")
    product = multiply(sparse(lap), [x for row in num for x in row])
    for i in range(size):
        for j in range(size):
            if product[i*size+j]*size != den*(size*int(i == j)-1):
                raise ArithmeticError("centered inverse certificate failed")
    return num, den


def verify(order, d, g, matrix):
    num, den = green(matrix)
    n = order-1
    size = len(matrix)
    if any(sum(row) != 3*(n-1) or row[i] != 3*(d-1) for i, row in enumerate(matrix)):
        raise ValueError("unexpected valency or diagonal")
    for i in range(size):
        for j in range(size):
            entry = size*(matrix[i][j] + (2*n+3)*int(i == j)) - 5*n
            if num[i][j]*(6*n*n*size) != den*entry:
                raise ArithmeticError("Green entry mismatch")
            if i == j:
                continue
            drop = num[i][i] - num[i][j] - num[j][i] + num[j][j]
            if drop <= 0 or drop*(3*n*n) != den*(2*n + 3*d - matrix[i][j]):
                raise ArithmeticError("resistance mismatch")
    pairs = size*(size-1)
    print(f"Q={order} d={d} g={g} N={size} entries={size**2} pairs={pairs}")
    return size**2, pairs


if __name__ == "__main__":
    checks = [verify(*record) for record in matrices()]
    if len(checks) != 116:
        raise ValueError("unexpected matrix count")
    entries, pairs = map(sum, zip(*checks, strict=True))
    print(f"matrices={len(checks)} entries={entries} pairs={pairs}")
