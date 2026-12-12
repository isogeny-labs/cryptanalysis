"""Certify two-root principal minors and compare direct voltage transfers."""

from characteristic_polynomial import divide, matrices
from green_matrix import green
from laplacian_cofactors import bareiss


def direct(lap, a, b, potential, scale, tau, principal):
    """Check all four endpoints by actual row replacement and elimination."""
    size = len(lap)
    keep = [i for i in range(size) if i != a and i != b]
    deleted = [[lap[i][j] for j in keep] for i in keep]
    if bareiss(deleted) != principal:
        raise ArithmeticError("principal deletion mismatch")
    pinned = lap[:]
    pinned[b] = [int(j == b) for j in range(size)]
    pinned[a] = [int(j == a) for j in range(size)]
    if bareiss(pinned) != principal:
        raise ArithmeticError("coordinate row mismatch")
    trial = [(-1)**j * (j+1) for j in range(size)]
    pinned[a] = trial
    if scale*bareiss(pinned) != tau*sum(x*y for x, y in zip(trial, potential, strict=True)):
        raise ArithmeticError("dense test row mismatch")
    for c in range(size):
        for d in range(size):
            pinned[a] = [int(j == c) - int(j == d) for j in range(size)]
            if scale*bareiss(pinned) != tau*(potential[c] - potential[d]):
                raise ArithmeticError(("transfer mismatch", a, b, c, d))
    return size**2


def verify(order, d, g, matrix):
    # All numerical inputs to the certificate come from the matrix itself.
    size = len(matrix)
    lap = [[-x for x in row] for row in matrix]
    for i, row in enumerate(lap):
        row[i] -= sum(row)
    tau = bareiss([row[:-1] for row in lap[:-1]])
    if tau <= 0:
        raise ArithmeticError("nonpositive ground determinant")
    num, den = green(matrix)
    n = order-1
    if any(sum(row) != 3*(n-1) for row in matrix):
        raise ArithmeticError("unexpected row sums")
    pairs = transfers = deleted = 0
    for a in range(size):
        for b in range(size):
            if a == b:
                continue
            drop = num[a][a] - num[a][b] - num[b][a] + num[b][b]
            principal = divide(tau*drop, den)
            if principal <= 0 or principal*3*n*n != tau*(2*n + 3*d - matrix[a][b]):
                raise ArithmeticError(("principal formula mismatch", a, b))
            pairs += 1
            if size <= 12:
                potential = [row[a] - row[b] - num[b][a] + num[b][b] for row in num]
                transfers += direct(lap, a, b, potential, den, tau, principal)
                deleted += 1
    print(f"Q={order} d={d} g={g} N={size} pairs={pairs} direct={deleted} transfers={transfers}")
    return pairs, deleted, transfers


if __name__ == "__main__":
    checks = [verify(*record) for record in matrices()]
    pairs, deleted, transfers = map(sum, zip(*checks, strict=True))
    if len(checks) != 116 or pairs != 175368:
        raise ValueError("incomplete matrix or pair coverage")
    print(f"matrices={len(checks)} pairs={pairs} direct={deleted} transfers={transfers}")
