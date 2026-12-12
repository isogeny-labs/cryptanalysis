"""Replay the fixed Riemann–Roch norm fixtures over F_1009."""

from itertools import product

from sympy import S, groebner, symbols

PRIME = 1009
ORDER = 1013
GENERATOR = (0, 584)

RANDOM_INDICES = {
    3: (139, 156, 500),
    4: (287, 341, 394, 473),
    5: (44, 132, 186, 481, 482),
    6: (2, 134, 256, 352, 479, 481),
    7: (43, 53, 166, 171, 190, 220, 385),
    8: (9, 53, 129, 206, 272, 328, 425, 478),
}
SOLVABLE_RANDOM_INDICES = {
    7: (257, 324, 410, 433, 470, 476, 478),
    8: (3, 23, 79, 126, 203, 250, 257, 371),
}

# Each triple gives the solution count, affine basis degree and Macaulay degree.
PROGRESSION_EXPECTED = ((2, 2, 3), (2, 2, 3), (0, 0, 5), (0, 0, 7),
                        (8, 2, 7), (14, 3, 8))
RANDOM_EXPECTED = ((0, 0, 4), (0, 0, 4), (0, 0, 5), (0, 0, 7),
                   (0, 0, 8), (0, 0, 8))
SOLVABLE_RANDOM_EXPECTED = ((2, 2, 7), (2, 2, 8))


def cubic(x):
    return (x**3 + x + 14) % PRIME


def add(left, right):
    if left is None:
        return right
    if right is None:
        return left
    x, y = left
    u, v = right
    if x == u and (y + v) % PRIME == 0:
        return None
    if x == u:
        slope = (3*x*x + 1) * pow(2*y, -1, PRIME) % PRIME
    else:
        slope = (v-y) * pow(u-x, -1, PRIME) % PRIME
    w = (slope*slope - x-u) % PRIME
    return w, (slope*(x-w)-y) % PRIME


def rank_mod_prime(rows):
    pivots = {}
    for row in rows:
        for column in range(len(row)):
            entry = row[column]
            if entry == 0:
                continue
            if column not in pivots:
                inverse = pow(entry, -1, PRIME)
                pivots[column] = [value * inverse % PRIME for value in row]
                break
            row = [(a - entry*b) % PRIME for a, b in zip(row, pivots[column])]
    return len(pivots)


def count_solutions(indices, multiples, monomials):
    size = len(indices)
    evaluation = {}
    for index in indices:
        for signed_index in (index, -index):
            x, y = multiples[signed_index % ORDER]
            evaluation[signed_index] = [
                pow(x, power, PRIME) * (y if has_y else 1) % PRIME
                for power, has_y in monomials
            ]
    solutions = 0
    for signs in product((-1, 1), repeat=size):
        signed_indices = [index * sign for index, sign in zip(indices, signs)]
        nullity = size - rank_mod_prime(evaluation[i] for i in signed_indices)
        zero_sum = sum(signed_indices) % ORDER == 0
        assert nullity == int(zero_sum), signed_indices
        solutions += nullity
    return solutions


def measure(indices, multiples):
    size = len(indices)
    monomials = sorted(
        [(i, 0) for i in range(size // 2 + 1)]
        + [(i, 1) for i in range((size - 3) // 2 + 1)],
        key=lambda term: 2*term[0] + 3*term[1],
    )
    coefficients = symbols(f"c0:{size}")
    z = coefficients[-1]
    equations = []
    coordinates = [multiples[i][0] for i in indices]
    assert len(set(coordinates)) == size
    for x in coordinates:
        a = sum(c * pow(x, j, PRIME)
                for c, (j, has_y) in zip(coefficients, monomials) if not has_y)
        b = sum(c * pow(x, j, PRIME)
                for c, (j, has_y) in zip(coefficients, monomials) if has_y)
        equations.append(a*a - cubic(x)*b*b)

    options = {"modulus": PRIME, "order": "grevlex", "method": "buchberger"}
    homogeneous = groebner(equations, *coefficients, **options)
    z_free_leads = {
        poly.LM(order=homogeneous.order).exponents
        for poly in homogeneous.polys
        if poly.LM(order=homogeneous.order).exponents[-1] == 0
    }

    solutions = count_solutions(indices, multiples, monomials)
    if solutions:
        affine = groebner([eq.subs(z, 1) for eq in equations],
                          *coefficients[:-1], **options)
        assert not affine.contains(S.One)
        generators = [(g.total_degree(), g.homogenize(z).as_expr())
                      for g in affine.polys]
    else:
        generators = [(0, 1)]

    affine_degree = max(degree for degree, _ in generators)
    for bound in range(affine_degree, 2 * size + 1):
        if all(homogeneous.contains(g * z**(bound-degree))
               for degree, g in generators):
            return (solutions, affine_degree, bound), z_free_leads
    raise AssertionError(f"No Macaulay certificate in the search bound for {indices}")


def main():
    x, y = GENERATOR
    assert y*y % PRIME == cubic(x)
    multiples = [None, GENERATOR]
    for _ in range(2, ORDER):
        multiples.append(add(multiples[-1], GENERATOR))
    assert len(set(multiples)) == ORDER and add(multiples[-1], GENERATOR) is None

    print("m  fixture          solutions  affine GB  Macaulay", flush=True)
    for size in range(3, 9):
        fixtures = {
            "progression": (tuple(range(1, size+1)), PROGRESSION_EXPECTED[size-3]),
            "random": (RANDOM_INDICES[size], RANDOM_EXPECTED[size-3]),
        }
        if size in SOLVABLE_RANDOM_INDICES:
            fixtures["solvable random"] = (
                SOLVABLE_RANDOM_INDICES[size], SOLVABLE_RANDOM_EXPECTED[size-7],
            )

        top_pattern = None
        for label, (indices, expected) in fixtures.items():
            measured, z_free_leads = measure(indices, multiples)
            assert measured == expected, (size, label, measured, expected)
            if top_pattern is None:
                top_pattern = z_free_leads
            assert top_pattern == z_free_leads, (size, label)
            solutions, affine_degree, macaulay_degree = measured
            print(f"{size}  {label:15}  {solutions:9}  {affine_degree:9}  {macaulay_degree:8}",
                  flush=True)


if __name__ == "__main__":
    main()
