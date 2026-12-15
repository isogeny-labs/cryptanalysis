"""Verify count exclusions on the joint endpoint ledger by exact charges."""
from copy import deepcopy
import csv
import json
from pathlib import Path
import sys
import tempfile
from unittest import TestCase

parent = Path("../multiset_joint_endpoints_20261214")
sys.path.insert(0, str(Path("../multiset_joint_counts_20261214").resolve()))
from test_joint import load, read_prices, walk, verify


def exchange(common, masks, tables, candidates):
    # Each common low serves exactly the eight large fibers.
    assert common[6].isdisjoint(common[15]) and common[7].isdisjoint(common[14])
    assert common[6] | common[15] == common[7] | common[14]
    source = Path("../multiset_support14_20261214/trees.json")
    removed = set()
    seen = set()
    for pack, n, tree in json.loads(source.read_text()):
        if 7 not in pack:
            continue
        assert 14 in pack and n == 12
        p = tuple(sorted(({6, 15} | (set(pack) - {7, 14}))))
        assert len(p) == 5
        # Replay with the actual substituted pack, including its misses.
        walk(tree, tables, masks, [common[i] for i in p], {(0, 0): (0, n)}, seen)
        removed.update(key for key in candidates if key[:2] == (p, n))
    assert len(seen) == 68 and len(removed) == 7
    return removed


def classify(trees, tables, masks, common, packs, prior):
    with (parent / "ledger.csv").open() as stream:
        intervals = [(tuple(map(int, r["pack"].split())), int(r["n"]), int(r["lo"]), int(r["hi"]))
                     for r in csv.DictReader(stream)]
    assert len({(p, n) for p, n, *_ in intervals}) == len(intervals) == 37
    assert len({p for p, *_ in intervals}) == 19
    candidates = {(p, n, f) for p, n, lo, hi in intervals for f in range(lo, hi+1)}
    assert len(candidates) == 185
    removed = exchange(common, masks, prior, candidates)
    candidates -= removed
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
    assert len(results) == 5 and len(seen) == 25
    assert len(candidates) == 173
    output = ["pack,n,lo,hi"]
    for p, n, lo, hi in intervals:
        values = {f for q, m, f in candidates if (q, m) == (p, n)}
        if not values:
            assert all((p, n, f) in removed for f in range(lo, hi+1))
            continue
        assert values == set(range(min(values), max(values)+1))
        output.append(f"{' '.join(map(str, p))},{n},{min(values)},{max(values)}")
    assert len(output) == 36 and len({p for p, _, _ in candidates}) == 19
    for p, n, f in candidates:
        if n == 22 - 2*len(p):
            sites = set().union(*(common[i] for i in p))
            assert 93 not in sites and 259 in sites
        if p in ((0, 8, 9, 15, 17), (1, 8, 9, 15, 17)) and n in (12, 14):
            assert f in (9, 10)
    return "\n".join(output)+"\n", results


def test_site93(root):
    masks, common, packs, occupied = load(root)
    trees = json.loads(Path("trees.json").read_text())
    with tempfile.TemporaryDirectory() as tmp:
        tables = read_prices(Path(tmp), masks)
        from contextlib import chdir
        prior_dir = Path(tmp) / "prior"
        prior_dir.mkdir()
        with chdir("../multiset_support14_20261214"):
            prior = read_prices(prior_dir, masks)
        args = masks, common, packs, prior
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
            classify(trees, tables, masks, wrong, packs, prior)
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
    print(len(results), "exclusions,", len(tables), "schedules, five controls passed")


if __name__ == "__main__":
    if not __debug__:
        raise RuntimeError("checks require assertions")
    test_site93(Path(sys.argv[1]))
