"""Derive the last fourteen scopes and certify the capacity of scope 7675."""
from collections import Counter
from itertools import combinations_with_replacement as words
from math import comb
from pathlib import Path
import subprocess
import sys
from unittest import TestCase

for folder in ("packing", "completion"):
    sys.path.insert(0, str(Path(f"../multiset_{folder}_20261214").resolve()))
from test_packing import bits, checks, domains, evaluate
from diagnose import echelon, N

L = 7475
USUAL = L | 8 | 64 | 128
SPECIAL = L | 4 | 512
HEAVY = (4130, 2320)


def read(path):
    return [tuple(map(int, line.split())) for line in Path(path).read_text().splitlines()]


def reserve(masks, evaluation, used, scope, row, degree):
    assert 0 < scope < 8192 and 0 < len(row) < 13
    seen = 0
    for i in row:
        assert 0 <= i < len(masks)
        hit = masks[i] & scope
        assert hit and not hit & (seen | used[i])
        seen |= hit
        used[i] |= hit
    assert seen == scope
    for triple in HEAVY:
        assert any((masks[i] & triple).bit_count() >= 2 and masks[i] & triple & scope for i in row)
    width = comb(degree + 3, 3)

    def vector(i):
        return evaluation[i][:width].ljust(N, b'\0')

    zeros = (vector(i) for i, mask in enumerate(masks) if mask & scope and i not in row)
    reduce = echelon(zeros)
    assert all(any(reduce(vector(i))) for i in row), (scope, row, degree)


def capacity(rows, weights, scale, pack):
    assert all(v > 0 for v in weights.values())
    assert all(sum(weights.get(i, 0) for i in r) >= scale for r in rows)
    assert sum(weights.values()) < 12 * scale
    assert len(pack) == 11 and all(tuple(sorted(r)) in rows for r in pack)
    assert len(set().union(*pack)) == sum(map(len, pack))


def test_residual(binary):
    points, masks = domains()
    assert len(points) == 295
    for triple in HEAVY:
        assert triple.bit_count() == 3 and not triple & ~L
        assert sum((m & triple).bit_count() >= 2 for m in masks) == 58
    coords = list(zip(*(points + [(0, 0, 0)] * (N - len(points)))))
    columns = [evaluate(w, coords) for d in range(11) for w in words(range(3), d)]
    evaluation = list(map(bytes, zip(*columns)))[:len(points)]
    dual = checks(points, 10)
    assert all(len(v) == 45 for v in dual.values())
    for seed, scale, counts in [(441, 4, (3414, 1621, 2256)), (500, 6, (3721, 1757, 1968))]:
        fixed = read(f"seed{seed}.txt")
        assert len(fixed) == 43
        used = [0] * len(points)
        for j, (scope, *row) in enumerate(fixed):
            reserve(masks, evaluation, used, scope, row, 9 if j < 19 else 10)
        for b in bits(8191):
            need = sum(bool(m & b) for m in masks) - 1 - sum(bool(s & b) for s, *_ in fixed)
            assert need == (14 if b & L else 13 if b & USUAL else 1), (b, need)
        data = ''.join(' '.join(map(str, (m, u, *dual[p]))) + '\n'
                       for m, u, p in zip(masks, used, points, strict=True))
        result = subprocess.run([binary], input=data, capture_output=True, text=True, check=True)
        tally = Counter()
        rows = set()
        for line in result.stdout.splitlines():
            s, *row = map(int, line.split())
            tally[s] += 1
            if s == USUAL:
                rows.add(tuple(sorted(row)))
        assert tally == dict(zip((L | 4, SPECIAL, USUAL), counts)), tally
        assert len(rows) == counts[-1]
        weights = dict(read(f"weights{seed}.txt"))
        pack = read(f"pack{seed}.txt")
        capacity(rows, weights, scale, pack)
        reject = TestCase().assertRaises
        with reject(AssertionError):
            capacity(rows, {}, scale, pack)
        with reject(AssertionError):
            capacity(rows, weights, scale, [pack[0]] * 11)
        with reject(AssertionError):
            capacity(rows, {i: 2*v for i, v in weights.items()}, scale, pack)
        for row in pack:
            reserve(masks, evaluation, used, USUAL, row, 10)
        print(seed, tally, sum(weights.values()), scale, len(pack), flush=True)


if __name__ == "__main__":
    if not __debug__:
        raise RuntimeError("replay requires assertions")
    test_residual(Path(sys.argv[1]).resolve())
