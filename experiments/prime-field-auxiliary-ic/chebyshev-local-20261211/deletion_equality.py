"""Compare determinant equality and strictness with the union response block."""

from itertools import combinations_with_replacement

from boundary_flux import multiply
from characteristic_polynomial import matrices
from harmonic_measure import certify, measure
from principal_complements import determinant


def pairs(n):
    if n <= 9:
        keys = [frozenset(i for i in range(n) if mask & (1 << i))
                for mask in range(1, 1 << n)]
        for a, b in combinations_with_replacement(keys, 2):
            if not a.isdisjoint(b):
                yield a, b
    else:
        vertices = frozenset(range(n))
        even = frozenset(range(0, n, 2))
        yield vertices, vertices
        yield even, vertices
        yield vertices-{0}, vertices-{n-1}
        yield vertices-{1, 2, n-1}, vertices-{3, 4, n-1}
        yield even, (vertices-even) | {0}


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
                raise ArithmeticError("nonpositive determinant")
        return minors[key]

    def response(key):
        if key not in responses:
            m, s = measure(lap, sorted(key))
            certify(lap, key, m, s)
            # All entries share the positive denominator s.
            responses[key] = multiply(lap, m)
        return responses[key]

    total = nested = other_equal = strict = 0
    for a, b in pairs(n):
        union = a | b
        common = a & b
        if not common:
            raise ValueError("empty intersection")
        gap = minor(a)*minor(b)-minor(common)*minor(union)
        r = response(union)
        left, right = a-b, b-a
        zero, negative = True, False
        for i in left:
            for j in right:
                x = r[i][j]
                if x > 0 or x != r[j][i]:
                    raise ArithmeticError("invalid off-diagonal response")
                if x:
                    zero = False
                if x < 0:
                    negative = True
        if gap < 0 or (gap == 0) != zero or (gap > 0) != negative:
            raise ArithmeticError("determinant criteria")
        total += 1
        if not left or not right:
            nested += 1
        elif zero:
            other_equal += 1
        else:
            strict += 1
    # Ordered overlapping pairs number 4^n-3^n, with 2^n-1 fixed by exchange.
    expected = (4**n-3**n+2**n-1)//2 if n <= 9 else 5
    if total != expected or nested != (3**n-2**n if n <= 9 else 2):
        raise ValueError("incomplete pair coverage")
    print(f"Q={order} d={d} g={g} N={n} pairs={total} nested={nested} "
          f"other_equal={other_equal} strict={strict}")
    return total, nested, other_equal, strict


if __name__ == "__main__":
    results = [verify(*record) for record in matrices()]
    total, nested, other, strict = map(sum, zip(*results, strict=True))
    if (len(results), total) != (116, 1096208) or nested+other+strict != total:
        raise ValueError("unexpected test coverage")
    print(f"matrices={len(results)} pairs={total} nested={nested} "
          f"other_equal={other} strict={strict}")
