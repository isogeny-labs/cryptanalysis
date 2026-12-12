"""Exact support and local extrema checks for harmonic measure."""

from characteristic_polynomial import matrices
from graph_separation import traverse
from harmonic_measure import certify, measure
from principal_complements import cases


def verify(order, d, g, matrix):
    n = len(matrix)
    vertices = frozenset(range(n))
    adj = [tuple(j for j, w in enumerate(row) if w > 0 and i != j)
           for i, row in enumerate(matrix)]
    lap = [[-x for x in row] for row in matrix]
    for i, row in enumerate(lap):
        row[i] += 3*(order-2)
        if sum(row):
            raise ArithmeticError("invalid valency")
    # All three inputs have common denominator seven.
    data = ([3]*n, [(-1)**i*(2*i+1) for i in range(n)], [i % 3 for i in range(n)])
    sets = components = interior = entries = positive = constant = strict = 0
    for subset, _ in cases(n):
        boundary = frozenset(subset)
        m, scale = measure(lap, subset)
        certify(lap, boundary, m, scale)
        unseen = set(vertices-boundary)
        while unseen:
            root = min(unseen)
            reached = traverse(adj, [root], boundary)
            support = reached & boundary
            component = reached-boundary
            if not support or not component <= unseen:
                raise ArithmeticError("invalid component or empty support")
            components += 1
            unseen.difference_update(component)
            for i in component:
                if traverse(adj, [i], boundary) != reached:
                    raise ArithmeticError("inconsistent interior component")
                for j, x in enumerate(m[i]):
                    if (x > 0) != (j in support) or (x == 0) != (j not in support):
                        raise ArithmeticError("harmonic support")
                interior += 1
                entries += n
                positive += len(support)
                for f in data:
                    value = sum(x*y for x, y in zip(m[i], f, strict=True))
                    low = scale*min(f[j] for j in support)
                    high = scale*max(f[j] for j in support)
                    if low == high:
                        if value != low:
                            raise ArithmeticError("constant on reachable boundary")
                        constant += 1
                    else:
                        if not low < value < high:
                            raise ArithmeticError("strict extrema")
                        strict += 1
        sets += 1
    print(f"Q={order} d={d} g={g} N={n} sets={sets} components={components} "
          f"interior={interior} entries={entries} positive={positive} "
          f"constant={constant} strict={strict}")
    return sets, components, interior, entries, positive, constant, strict


if __name__ == "__main__":
    results = [verify(*record) for record in matrices()]
    sets, components, interior, entries, positive, constant, strict = map(sum, zip(*results, strict=True))
    if (len(results), sets) != (116, 42070) or constant+strict != 3*interior:
        raise ValueError("unexpected coverage")
    print(f"matrices={len(results)} sets={sets} components={components} "
          f"interior={interior} entries={entries} positive={positive} "
          f"constant={constant} strict={strict}")
