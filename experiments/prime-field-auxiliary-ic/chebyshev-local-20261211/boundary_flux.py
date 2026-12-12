"""Exact Dirichlet-to-Neumann certificates for the weighted quotient Laplacians."""

from characteristic_polynomial import matrices
from harmonic_measure import certify, measure
from principal_complements import cases


def multiply(left, right):
    """Return the integer product, skipping zero entries on either side."""
    columns = [[(j, y) for j, y in enumerate(row) if y] for row in right]
    result = []
    for row in left:
        out = [0]*len(right)
        for k, x in enumerate(row):
            if x:
                for j, y in columns[k]:
                    out[j] += x*y
        result.append(out)
    return result


def apply(matrix, v):
    return [sum(x*y for x, y in zip(row, v, strict=True) if x) for row in matrix]


def quadratic(matrix, v):
    return sum(x*y for x, y in zip(v, apply(matrix, v), strict=True))


def check_flux(lap, subset):
    n = len(lap)
    boundary = set(subset)
    m, scale = measure(lap, subset)
    certify(lap, boundary, m, scale)
    flux = multiply(lap, m)
    gram = multiply(zip(*m, strict=True), flux)
    for i, row in enumerate(flux):
        if sum(row):
            raise ArithmeticError("response row sum")
        for j, x in enumerate(row):
            if gram[i][j] != scale*x or flux[j][i] != x:
                raise ArithmeticError("factorization or symmetry")
            if x and (i not in boundary or j not in boundary):
                raise ArithmeticError("support")
            if i != j and x > 0:
                raise ArithmeticError("off-diagonal sign")
            if len(boundary) == n and x != scale*lap[i][j]:
                raise ArithmeticError("full response")
            if len(boundary) == 1 and x:
                raise ArithmeticError("singleton response")

    # The response form is a sum of squares with weights -flux[i][j].
    # Connectivity of the positive weights certifies its boundary kernel.
    reached = {subset[0]}
    todo = list(reached)
    while todo:
        i = todo.pop()
        for j in boundary:
            if flux[i][j] < 0 and j not in reached:
                reached.add(j)
                todo.append(j)
    if reached != boundary:
        raise ArithmeticError("disconnected response")

    # Numerators over 7. The second input varies only off the boundary.
    f = [(-1)**i*(2*i+1) for i in range(n)]
    for v in (f, [3 if i in boundary else x for i, x in enumerate(f)]):
        energy = quadratic(lap, apply(m, v))
        if energy != scale*quadratic(flux, v) or energy < 0:
            raise ArithmeticError("energy identity")
        if (energy == 0) != (len({v[i] for i in boundary}) == 1):
            raise ArithmeticError("constant boundary criterion")


def verify(order, d, g, matrix):
    n = len(matrix)
    lap = [[-x for x in row] for row in matrix]
    for i, row in enumerate(lap):
        row[i] += 3*(order-2)
        if sum(row):
            raise ArithmeticError("invalid valency")
    count = single = full = 0
    for subset, _ in cases(n):
        check_flux(lap, subset)
        count += 1
        single += len(subset) == 1
        full += len(subset) == n
    print(f"Q={order} d={d} g={g} N={n} sets={count} singleton={single} full={full}")
    return count, single, full


if __name__ == "__main__":
    results = [verify(*record) for record in matrices()]
    sets, single, full = map(sum, zip(*results, strict=True))
    if (len(results), sets, single, full) != (116, 42070, 380, 116):
        raise ValueError("unexpected test coverage")
    print(f"matrices={len(results)} sets={sets} singleton={single} full={full} forms={2*sets}")
