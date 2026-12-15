"""Verify count exclusions on the support-14 ledger by exact charges."""
from copy import deepcopy
import csv
import json
from pathlib import Path
import sys
import tempfile
from unittest import TestCase

parent = Path("../multiset_support14_20261214")
sys.path.insert(0, str(Path("../multiset_joint_counts_20261214").resolve()))
from test_joint import load, read_prices, walk, verify


def classify(trees, tables, masks, common, packs):
    with (parent / "ledger.csv").open() as stream:
        intervals = [(tuple(map(int, r["pack"].split())), int(r["n"]), int(r["lo"]), int(r["hi"]))
                     for r in csv.DictReader(stream)]
    assert len({(p, n) for p, n, *_ in intervals}) == len(intervals) == 37
    assert len({p for p, *_ in intervals}) == 19
    candidates = {(p, n, f) for p, n, lo, hi in intervals for f in range(lo, hi+1)}
    assert len(candidates) == 195
    seen = set()
    results = {}
    for key, n, f, tree in trees:
        p = tuple(key)
        assert type(n) is int and type(f) is int
        assert p in packs and (p, n, f) in candidates
        candidates.remove((p, n, f))
        start = len(seen)
        # Only these two counts are exact. The verifier enforces the
        # appropriate sign on every other adjustment down either arm.
        gap = walk(tree, tables, masks, [common[i] for i in p],
                   {(0, 0): (0, n), (-2, 0): (0, f)}, seen)
        results[p, n, f] = len(seen) - start, gap
    assert seen == set(tables)
    assert len(results) == 10 and len(seen) == 32
    output = ["pack,n,lo,hi"]
    for p, n, _, _ in intervals:
        values = {f for q, m, f in candidates if (q, m) == (p, n)}
        assert values and values == set(range(min(values), max(values)+1))
        output.append(f"{' '.join(map(str, p))},{n},{min(values)},{max(values)}")
    assert all(f >= {12: 9, 13: 6, 14: 8}[n] for p, n, f in candidates if p[0] in (0, 1))
    assert all((n == 13 and 8 <= f <= 10) for p, n, f in candidates
               if 14 in p and p[0] in (0, 1))
    assert all(f in (9, 10) for p, n, f in candidates if n == 12 and p[1:] == (8, 9, 15, 17) and p[0] in (0, 1))
    return "\n".join(output)+"\n", results


def test_endpoints(root):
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
        verify(root, masks, tables, occupied)
    print(len(results), "exclusions,", len(tables), "schedules, four controls passed")


if __name__ == "__main__":
    if not __debug__:
        raise RuntimeError("checks require assertions")
    test_endpoints(Path(sys.argv[1]))
