"""Exact projection to three fibers, with local witnesses on actual site indices."""
from collections import Counter
from itertools import permutations, product

I = (1, 2, 4)
CYCLE = ((1, 2), (2, 4), (4, 1))


def allowed(o):
    # o[i] is the incidence mask of the site omitted on i.
    loss = sum((0, 0, 3, 2)[x.bit_count()] for x in o.values())
    turns = sum((o[i] == i+j) - (o[j] == i+j) for i, j in CYCLE)
    return (loss, abs(turns)) in {(6, 0), (8, 0), (9, 1)}


def witness(masks, omit, misses):
    # At most one deficient row uses a double on j but skips i.
    o = {i: masks[omit[i]] for i in I}
    choices = list(permutations(I)) if all(x.bit_count() == 2 for x in o.values()) else [()]
    for d in choices:
        for counts in product(range(misses + 1), repeat=3):
            pair = dict(zip(I, counts))
            full = {}
            for i, j in permutations(I, 2):
                full[i, j] = 15 - (o[j] == i+j) - pair[i] - (d[:2] == (i, j))
            if any(full[i, j] != full[j, i] for i, j in CYCLE):
                continue
            rows, half, singles = [], {}, {}
            for i, j in CYCLE:
                both = [x for x, m in enumerate(masks) if m == i+j and x not in (omit[i], omit[j])]
                if len(both) < full[i, j]:
                    break
                used = both[:full[i, j]]
                rows.extend({i: x, j: x} for x in used)
                for a, b in ((i, j), (j, i)):
                    half[a, b] = [x for x, m in enumerate(masks)
                                  if m == i+j and x != omit[b] and x not in used]
            else:
                if d:
                    i, j, k = d
                    rows.append({j: half[i, j].pop()})
                for i, j, k in ((1, 2, 4), (2, 4, 1), (4, 1, 2)):
                    assert len(half[i, j]) == len(half[i, k]) == pair[i]
                    rows.extend({j: x, k: y} for x, y in zip(half[i, j], half[i, k]))
                    singles[i] = [x for x, m in enumerate(masks) if m == i and x != omit[i]]
                for x, m in enumerate(masks):
                    if m == 7:
                        row = {i: x for i in I if omit[i] != x}
                        if row:
                            rows.append(row)
                for row in rows:
                    for i in I:
                        if singles[i] and all(not masks[x] & i for x in row.values()):
                            row[i] = singles[i].pop()
                if not any(singles.values()):
                    return rows
    raise AssertionError(omit)


def check(masks, omit, rows):
    assert len(rows) == 57
    for i in I:
        expected = [x for x, m in enumerate(masks) if m & i and x != omit[i]]
        assert sorted(row[i] for row in rows if i in row) == expected
    for row in rows:
        assert row
        for i in row:
            assert [x for x in set(row.values()) if masks[x] & i] == [row[i]]


def classify(raw, group, n):
    masks = [sum(i for i, b in zip(I, group) if x & (1 << b)) for x in raw]
    assert all(masks.count(m) == (0, n, 15, 13)[m.bit_count()] for m in range(1, 8))
    # Equal mask and equal site are separate questions. Relabel sites of
    # each mask in order of first use to obtain a canonical representative.
    pool = {m: [x for x, r in enumerate(masks) if r == m] for m in range(1, 8)}
    cases = Counter()
    for triple in product(*[[x for x, m in enumerate(masks) if m & i] for i in I]):
        seen, count = {}, Counter()
        for x in triple:
            if x not in seen:
                m = masks[x]
                seen[x] = pool[m][count[m]]
                count[m] += 1
        cases[tuple(seen[x] for x in triple)] += 1
    accepted, total = set(), 0
    for triple, mult in cases.items():
        o = dict(zip(I, map(masks.__getitem__, triple)))
        if not allowed(o) or (o[1] == o[2] == o[4] == 7 and len(set(triple)) != 1):
            continue
        omit = dict(zip(I, triple))
        rows = witness(masks, omit, 15-n)
        check(masks, omit, rows)
        total += mult
        accepted.add(tuple(o.values()))
    assert len(accepted) == 19
    assert total == 6*(n+13)*225 + 6*15**3 + 13
    print(group, len(accepted), total, sum(cases.values()))
