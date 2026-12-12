"""Certify three-vertex principal minors by rational potential responses."""

from itertools import combinations
from math import comb, gcd

from characteristic_polynomial import divide, matrices
from green_matrix import green
from laplacian_cofactors import bareiss


def verify(order, d, g, matrix):
    size = len(matrix)
    lap = [[-x for x in row] for row in matrix]
    for i, row in enumerate(lap):
        row[i] -= sum(row)
    tau = bareiss([row[:-1] for row in lap[:-1]])
    if tau <= 0:
        raise ArithmeticError("nonpositive cofactor")
    num, den = green(matrix)
    common = gcd(den, *(x for row in num for x in row))
    num = [[divide(x, common) for x in row] for row in num]
    den = divide(den, common)
    # One response entry at i for injection at j and ground c, scaled by den.
    def response(i, j, c):
        return num[i][j] - num[i][c] - num[c][j] + num[c][c]

    n = order-1
    if any(sum(row) != 3*(n-1) for row in matrix):
        raise ArithmeticError("unexpected valency")
    # The weight prediction gives resistance numerators over 3*n^2.
    resist = [[2*n+3*d-w for w in row] for row in matrix]
    scale = 4*(3*n*n)**2
    triples = direct = 0
    for a, b, c in combinations(range(size), 3):
        det = (response(a, a, c)*response(b, b, c)
               - response(a, b, c)*response(b, a, c))
        x, y, z = resist[a][c], resist[b][c], resist[a][b]
        symmetric = 2*(x*y+y*z+z*x) - x*x - y*y - z*z
        if det <= 0 or det*scale != symmetric*den*den:
            raise ArithmeticError(("triple response mismatch", a, b, c))
        principal = divide(tau*det, den*den)
        if size <= 12:
            keep = [i for i in range(size) if i not in (a, b, c)]
            deleted = [[lap[i][j] for j in keep] for i in keep]
            if bareiss(deleted) != principal:
                raise ArithmeticError(("deletion mismatch", a, b, c))
            direct += 1
        triples += 1
    if triples != comb(size, 3):
        raise ValueError("incomplete triple enumeration")
    print(f"Q={order} d={d} g={g} N={size} triples={triples} direct={direct}")
    return triples, direct


if __name__ == "__main__":
    checks = [verify(*record) for record in matrices()]
    triples, direct = map(sum, zip(*checks, strict=True))
    if (len(checks), triples, direct) != (116, 6336526, 2845):
        raise ValueError("unexpected coverage")
    print(f"matrices={len(checks)} triples={triples} direct={direct}")
