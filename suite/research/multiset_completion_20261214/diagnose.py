"""Find forced zeros directly in the evaluation map for a proposed assignment."""
from itertools import combinations_with_replacement as words
from math import comb
from pathlib import Path
import sys

sys.path.insert(0, str(Path('../multiset_seven_cuts_20261214').resolve()))
from test_seven_cuts import N, REDUCE, SCALE, evaluate, sylvester


def echelon(rows):
    # A pivot stores each multiple of its negative as packed bytes.
    pivots = {}

    def residual(v):
        while v.strip(b'\0'):
            j = N - len(v.lstrip(b'\0'))
            if j not in pivots:
                return v
            x = int.from_bytes(v, 'little') + pivots[j][v[j]]
            v = x.to_bytes(N, 'little').translate(REDUCE)
        return v

    for v in rows:
        w = residual(v)
        if w.strip(b'\0'):
            j = N - len(w.lstrip(b'\0'))
            unit = w.translate(SCALE[pow(w[j], -1, 13)])
            pivots[j] = [int.from_bytes(unit.translate(SCALE[-k]), 'little')
                         for k in range(13)]
    return residual


def check(path, low):
    a = [list(map(int, line.split())) for line in path.read_text().splitlines()]
    assert len(a) == 58 and all(len(r) == 13 and min(r) >= -1 for r in a)
    assert min(a[0]) >= 0
    triples = list(words(range(13), 3))
    masks = {}
    for u, v, w in triples:
        p = ((u+v+w) % 13, (u*v+v*w+u*w) % 13, u*v*w % 13)
        s = sum(1 << t for t in range(13) if not sylvester((u, v, w), t))
        if s:
            assert p not in masks
            masks[p] = s
    sites = sorted(masks)
    assert len(sites) == 295
    m = [masks[p] for p in sites]
    for t in range(13):
        assert sorted(r[t] for r in a if r[t] >= 0) == [
            i for i, s in enumerate(m) if s >> t & 1]
    coords = list(zip(*(sites + [(0, 0, 0)] * (N - len(sites)))))
    columns = [evaluate(word, coords) for d in range(13) for word in words(range(3), d)]
    rows = list(map(bytes, zip(*columns)))[:len(sites)]
    failures = []
    for j, r in enumerate(a[1:], 1):
        scope = sum(1 << t for t, i in enumerate(r) if i >= 0)
        indicated = set(r) - {-1}
        assert indicated and all(r[t] == i for i in indicated for t in range(13)
                                 if m[i] & scope & (1 << t))
        zeros = [i for i, s in enumerate(m) if s & scope and i not in indicated]
        for d in range(9 if j <= low else 10, 13):
            width = comb(d + 3, 3)

            def truncate(i):
                return rows[i][:width].ljust(N, b'\0')

            reduce = echelon(map(truncate, zeros))
            forced = sorted(i for i in indicated if not any(reduce(truncate(i))))
            if not forced:
                break
            failures.append((j, d, scope, forced))
        else:
            raise ValueError(f'row {j} still fails at degree twelve')
    return failures


if __name__ == '__main__':
    if not __debug__:
        raise RuntimeError('enable assertions')
    bad = check(Path('partial.txt'), 18)
    print(bad)
    assert bad == [(42, 10, 8119, [35, 47, 181, 206, 259]), (42, 11, 8119, [35])]
    assert not check(Path('../multiset_exchange_20261214/assignments.txt'), 17)
