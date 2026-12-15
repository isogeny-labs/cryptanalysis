"""Compare positive-edge traversal to exact responses and deletion minors."""

from boundary_flux import multiply
from characteristic_polynomial import matrices
from deletion_equality import pairs
from harmonic_measure import certify, measure
from principal_complements import cases, determinant


def traverse(adj, starts, blocked):
    """Visit neighbors of reached vertices, stopping when a blocked vertex is hit."""
    seen = set(starts)
    pending = list(starts)
    while pending:
        i = pending.pop()
        for j in adj[i]:
            if j not in seen:
                seen.add(j)
                if j not in blocked:
                    pending.append(j)
    return seen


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
    sets = entries = zero = 0
    for subset, _ in cases(n):
        boundary = frozenset(subset)
        m, s = measure(lap, subset)
        certify(lap, boundary, m, s)
        response = multiply(lap, m)
        for i in boundary:
            reached = traverse(adj, [i], boundary)
            for j in boundary:
                if i == j:
                    continue
                x = response[i][j]
                if (x < 0) != (j in reached) or (x == 0) != (j not in reached):
                    raise ArithmeticError("response support")
                entries += 1
                zero += x == 0
        sets += 1

    minors = {}

    def minor(key):
        if key not in minors:
            keep = sorted(vertices-key)
            minors[key] = determinant([[lap[i][j] for j in keep] for i in keep])
            if minors[key] <= 0:
                raise ArithmeticError("nonpositive deletion determinant")
        return minors[key]

    total = separated = strict = 0
    for a, b in pairs(n):
        common = a & b
        left, right = a-b, b-a
        # Starts and targets lie outside the deleted set, which is never expanded.
        connected = not traverse(adj, left, common).isdisjoint(right)
        gap = minor(a)*minor(b)-minor(common)*minor(a | b)
        if (gap > 0) != connected or (gap == 0) != (not connected):
            raise ArithmeticError("graph separation")
        total += 1
        separated += not connected
        strict += connected
    print(f"Q={order} d={d} g={g} N={n} sets={sets} entries={entries} zero={zero} "
          f"pairs={total} separated={separated} strict={strict}")
    return sets, entries, zero, total, separated, strict


if __name__ == "__main__":
    results = [verify(*record) for record in matrices()]
    sets, entries, zero, total, separated, strict = map(sum, zip(*results, strict=True))
    if (len(results), sets, total, separated, strict) != (116, 42070, 1096208, 174727, 921481):
        raise ValueError("unexpected coverage")
    print(f"matrices={len(results)} sets={sets} entries={entries} zero={zero} "
          f"pairs={total} separated={separated} strict={strict}")
