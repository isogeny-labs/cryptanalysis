"""Certify quotient Laplacian adjugates from integer matrix entries."""

from characteristic_polynomial import divide, matrices


def bareiss(rows):
    """Exact determinant by fraction-free elimination, including the empty minor."""
    a = [row[:] for row in rows]
    n = len(a)
    if not n:
        return 1
    sign = previous = 1
    for k in range(n - 1):
        if not a[k][k]:
            swap = next((i for i in range(k + 1, n) if a[i][k]), None)
            if swap is None:
                return 0
            a[k], a[swap] = a[swap], a[k]
            sign = -sign
        pivot = a[k][k]
        for row in a[k+1:]:
            factor = row[k]
            for j in range(k + 1, n):
                row[j] = divide(row[j]*pivot - factor*a[k][j], previous)
            row[k] = 0
        previous = pivot
    return sign * a[-1][-1]


def certificate(matrix):
    """Construct the Laplacian and its adjugate without any field parameters."""
    size = len(matrix)
    if not size or any(len(row) != size for row in matrix):
        raise ValueError("expected a nonempty square matrix")
    lap = [[-x for x in row] for row in matrix]
    for i, row in enumerate(lap):
        row[i] -= sum(row)
    if any(map(sum, lap)) or any(map(sum, zip(*lap, strict=True))):
        raise ArithmeticError("ones must be both a left and a right null vector")

    # The nonzero minor gives rank at least N-1. The null vectors give the
    # reverse bound and span the two kernels. Every row and column of the
    # adjugate is therefore constant, with value fixed by its (0,0) entry.
    cofactor = bareiss([row[1:] for row in lap[1:]])
    if not cofactor:
        raise ArithmeticError("principal minor did not certify rank")
    adj = [[cofactor] * size for _ in range(size)]

    # Directly check all deleted row/column minors on small matrices too.
    direct = 0
    if size <= 12:
        for i in range(size):
            for j in range(size):
                minor = [row[:j] + row[j+1:] for t, row in enumerate(lap) if t != i]
                if (-1)**(i+j) * bareiss(minor) != adj[j][i]:
                    raise ArithmeticError("signed minor disagrees with certificate")
                direct += 1
    return adj, direct


def verify(order, d, g, matrix):
    adj, direct = certificate(matrix)
    size = len(matrix)
    n = order - 1
    q = divide(n, d*g)
    r = 3*(q-1)
    s = size-1-r
    if size != g*q*q or s < 0 or any(sum(row) != 3*(n-1) for row in matrix):
        raise ArithmeticError("inconsistent size or valency")
    expected = divide((2*n)**r * (3*n)**s, size)
    if expected <= 0 or any(x != expected for row in adj for x in row):
        raise ArithmeticError("adjugate mismatch")
    print(f"Q={order} d={d} g={g} N={size} rank={size-1} direct={direct} tau={adj[0][0]}")
    return size**2, direct


if __name__ == "__main__":
    checks = [verify(*record) for record in matrices()]
    if len(checks) != 116:
        raise ValueError("unexpected matrix count")
    entries, direct = map(sum, zip(*checks, strict=True))
    print(f"matrices={len(checks)} entries={entries} direct={direct}")
