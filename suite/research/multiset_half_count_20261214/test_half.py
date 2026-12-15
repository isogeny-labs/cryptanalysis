"""Verify the fractional projection and separate it from every integral completion."""
from collections import Counter
from copy import deepcopy
from itertools import combinations_with_replacement
import json
from pathlib import Path
import sys
from unittest import TestCase

sys.path.insert(0, str(Path("../multiset_residual_completion_20261214").resolve()))
from test_residual import N, bits, domains, evaluate, read, reserve

GROUP = 4259  # 0, 1, 5, 7, 12
HEAVY = 4130  # 1, 5, 12
PAIR = 34  # 1, 5


def prefix():
    points, masks = domains()
    assert len(points) == len(masks) == 295
    assert sum((t & HEAVY).bit_count() >= 2 for t in masks) == 58
    coords = list(zip(*(points + [(0, 0, 0)] * (N - len(points)))))
    columns = [evaluate(w, coords) for d in range(11)
               for w in combinations_with_replacement(range(3), d)]
    evaluation = list(map(bytes, zip(*columns)))[:len(points)]
    fixed = read("fixed.txt")
    assert len(fixed) == 25
    used = [0] * len(points)
    for j, (s, *row) in enumerate(fixed):
        reserve(masks, evaluation, used, s, row, 9 if j < 19 else 10)
    counts = {b: 58 - sum(bool(m & b) for m in masks)
              - sum(not s & b for s, *_ in fixed) for b in bits(8191)}
    assert min(counts.values()) >= 0
    misses = {b: counts[b] for b in bits(GROUP)}
    assert misses == {1: 0, 2: 0, 32: 1, 128: 2, 4096: 1}
    sites = Counter((m & GROUP, m & GROUP & ~u) for m, u in zip(masks, used) if m & GROUP)
    return misses, sites


def union(blocks):
    value = 0
    for a in blocks:
        assert a > 0 and not a & value
        value |= a
    return value


def fractional(lines, misses, sites):
    # Counts use half units. Match block demands and supplies by two marginals.
    demand, supply, rows, allocations = (Counter() for _ in range(4))
    skipped, omitted = Counter(), Counter()
    pairs = 0
    for line in lines:
        q, tag, *fields = line.split()
        q = int(q)
        assert q > 0
        v = list(map(int, fields))
        if tag == "R":
            s, *blocks = v
            assert s & HEAVY and not s & ~GROUP and union(blocks) == s
            rows[s] += q
            for b in bits(GROUP ^ s):
                skipped[b] += q
            for a in blocks:
                demand[s, a] += q
        elif tag == "S":
            t, free, *blocks = v
            keep = union(blocks)
            assert (t, free) in sites and not keep & ~free
            allocations[t, free] += q
            for b in bits(free ^ keep):
                omitted[b] += q
            for a in blocks:
                assert t & HEAVY != HEAVY or (a & HEAVY).bit_count() != 1
                supply[t, a] += q
        else:
            assert tag == "L"
            s, t, a = v
            assert s & t == a and a > 0
            demand[s, a] -= q
            pairs += q * (t == a == PAIR)
            supply[t, a] -= q
    assert sum(rows.values()) == 64
    assert all(skipped[b] == 2 * misses[b] and omitted[b] == 2 for b in bits(GROUP))
    assert allocations == Counter({key: 2*n for key, n in sites.items() if key[1]})
    assert not any(demand.values()) and not any(supply.values())
    assert pairs == 1


def partitions(mask):
    if mask == 0:
        yield ()
    else:
        first = mask & -mask
        a = mask
        while a:
            if a & first:
                for rest in partitions(mask ^ a):
                    yield (a, *rest)
            a = (a-1) & mask


def extrema(schedule, misses, sites):
    miss, drop = (dict(schedule[key]) for key in ("miss", "drop"))
    price = {(t, a): p for t, a, p in schedule["block"]}
    x = schedule["adjust"]
    assert all(type(v) is int for v in [x, *miss.values(), *drop.values(), *price.values()])
    types = {t for t, _ in sites}
    floor = None
    for scope in range(GROUP+1):
        if scope & ~GROUP or not scope & HEAVY:
            continue
        cheapest = {}
        for t in types:
            a = t & scope
            if a:
                p = price.get((t, a), 0)
                cheapest[a] = min(cheapest.get(a, p), p)
        for part in partitions(scope):
            if all(a in cheapest for a in part):
                charge = sum(cheapest[a] for a in part)
                charge += sum(miss.get(b, 0) for b in bits(GROUP ^ scope))
                floor = charge if floor is None else min(floor, charge)
    ceiling = 0
    for (t, free), count in sites.items():
        costs = []
        keep = free
        while True:
            for part in partitions(keep):
                if t & HEAVY == HEAVY and any((a & HEAVY).bit_count() == 1 for a in part):
                    continue
                c = sum(price.get((t, a), 0) - x * (t == a == PAIR) for a in part)
                costs.append(c + sum(drop.get(b, 0) for b in bits(free ^ keep)))
            if not keep:
                break
            keep = (keep-1) & free
        ceiling += count * max(costs)
    budget = ceiling + sum(misses[b]*miss.get(b, 0) - drop.get(b, 0) for b in bits(GROUP))
    return floor, budget, x


def separate(schedules, misses, sites):
    values = [extrema(s, misses, sites) for s in schedules]
    assert [(32*z - budget, x) for z, budget, x in values] == [(1, 2), (-1, -2)], values
    return values


def test_half():
    misses, sites = prefix()
    lines = Path("twice.txt").read_text().splitlines()
    schedules = json.loads(Path("prices.json").read_text())
    fractional(lines, misses, sites)
    values = separate(schedules, misses, sites)
    reject = TestCase().assertRaises
    for tag in ("R", "S", "L"):
        i = next(i for i, line in enumerate(lines) if line.split()[1] == tag)
        with reject(AssertionError):
            fractional(lines[:i] + lines[i+1:], misses, sites)
    for i in range(2):
        bad = deepcopy(schedules)
        bad[i]["block"] = []
        with reject(AssertionError):
            separate(bad, misses, sites)
    print("25 rows, doubled projection, prices", values, "five controls passed")


if __name__ == "__main__":
    if not __debug__:
        raise RuntimeError("checks require assertions")
    test_half()
