"""Verify count exclusions on the four-common-row ledger by exact charges."""
from copy import deepcopy
from concurrent.futures import ProcessPoolExecutor
import csv
import json
from pathlib import Path
import sys
import tempfile
from unittest import TestCase

parent = Path("../multiset_four_min_20261214")
sys.path.insert(0, str(Path("../multiset_joint_counts_20261214").resolve()))
from test_joint import load, read_prices, walk, verify


def classes(candidates, common, masks):
    groups = {}
    for p, n, f in candidates:
        used = [(i, b) for j in p for i in common[j] for b in range(13)
                if masks[i] & 7475 & (1 << b)]
        assert len(used) == len(set(used)) == 8 * len(p)
        groups.setdefault((frozenset(used), n, f), []).append(p)
    assert len(groups) == 119
    assert sum(len(v) == 2 for v in groups.values()) == 21
    for group in groups.values():
        if len(group) > 1:
            a, b = group
            assert set(a) ^ set(b) == {6, 7, 14, 15}


def classify(trees, tables, masks, common, packs):
    with (parent / "ledger.csv").open() as stream:
        intervals = [(tuple(map(int, r["pack"].split())), int(r["n"]), int(r["lo"]), int(r["hi"]))
                     for r in csv.DictReader(stream)]
    assert len({(p, n) for p, n, *_ in intervals}) == len(intervals) == 29
    assert len({p for p, *_ in intervals}) == 19
    candidates = {(p, n, f) for p, n, lo, hi in intervals for f in range(lo, hi+1)}
    assert len(candidates) == 150
    seen = set()
    results = {}
    for key, n, f, tree in trees:
        p = tuple(key)
        assert type(n) is int and type(f) is int
        assert p in packs and (p, n, f) in candidates
        candidates.remove((p, n, f))
        previous = seen.copy()
        # Only these two counts are exact. The verifier enforces the
        # appropriate sign on every other adjustment down either arm.
        gap = walk(tree, tables, masks, [common[i] for i in p],
                   {(0, 0): (0, n), (-2, 0): (0, f)}, seen)
        leaves = seen - previous
        results[p, n, f] = len(leaves), gap
        if 6 in p:
            assert 15 in p and 7 not in p and 14 not in p
            q = tuple(sorted((set(p) - {6, 15}) | {7, 14}))
            assert q in packs and (q, n, f) in candidates
            assert common[6] | common[15] == common[7] | common[14]
            assert common[6].isdisjoint(common[15]) and common[7].isdisjoint(common[14])
            repeat = set()
            other = walk(tree, tables, masks, [common[i] for i in q],
                         {(0, 0): (0, n), (-2, 0): (0, f)}, repeat)
            assert repeat == leaves and other == gap
            candidates.remove((q, n, f))
            results[q, n, f] = len(repeat), other
    assert seen == set(tables)
    assert len(trees) == 7 and len(results) == 10 and len(seen) == 183
    assert len(candidates) == 140
    output = ["pack,n,lo,hi"]
    for p, n, lo, hi in intervals:
        values = {f for q, m, f in candidates if (q, m) == (p, n)}
        if not values:
            assert all((p, n, f) in results for f in range(lo, hi+1))
            continue
        assert values == set(range(min(values), max(values)+1))
        output.append(f"{' '.join(map(str, p))},{n},{min(values)},{max(values)}")
    assert len(output) == 30 and len({p for p, _, _ in candidates}) == 19
    extremes = {(p, n, f) for p, n, f in candidates if f in (5, 12)}
    assert extremes == {(p, 15, f) for p in [(8, 9, 15, 17), (9, 15, 17, 19)]
                        for f in (5, 12)}
    for p, n, f in candidates:
        assert 5 <= f <= 12
        if len(p) == 4 and n == 14:
            assert 9 <= f <= 11
        if len(p) == 5:
            assert 6 <= f <= 11
            if n == 14 and (6 in p or 7 in p):
                assert f <= 10
    classes(candidates, common, masks)
    return "\n".join(output)+"\n", results


def test_full_interval(root):
    masks, common, packs, occupied = load(root)
    trees = json.loads(Path("trees.json").read_text())
    with tempfile.TemporaryDirectory() as tmp:
        tables = read_prices(Path(tmp), masks)
        args = masks, common, packs
        ledger, results = classify(trees, tables, *args)
        assert Path("ledger.csv").read_text() == ledger
        for key, row in results.items():
            print(key, row, flush=True)
        reject = TestCase().assertRaises
        with reject(AssertionError):
            classify(trees[:-1], tables, *args)
        with reject(AssertionError):
            classify(trees + trees[:1], tables, *args)
        wrong = list(common)
        wrong[6] = common[0]
        with reject(AssertionError):
            classify(trees, tables, masks, wrong, packs)
        bad = deepcopy(trees)
        bad[0][2] = 0
        with reject(AssertionError):
            classify(bad, tables, *args)
        bad = deepcopy(tables)
        term = next(v for t in bad.values() for v in t["adjust"]
                    if v[:2] not in ([0, 0], [-2, 0]) and v[2])
        term[2] *= -1
        with reject(AssertionError):
            classify(trees, bad, *args)
        # Split only by complete schedules. Every batch scans all streams.
        items = list(tables.items())
        with ProcessPoolExecutor(max_workers=3) as executor:
            jobs = [executor.submit(verify, root, masks, dict(items[i:i+48]), occupied)
                    for i in range(0, len(items), 48)]
            for job in jobs:
                job.result()
    print(len(results), "exclusions,", len(tables), "schedules, five controls passed")


if __name__ == "__main__":
    if not __debug__:
        raise RuntimeError("checks require assertions")
    test_full_interval(Path(sys.argv[1]))
