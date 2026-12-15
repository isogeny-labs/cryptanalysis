"""Verify count exclusions under the final miss split by exact charges."""
from copy import deepcopy
from concurrent.futures import ProcessPoolExecutor
import csv
import json
from pathlib import Path
import sys
import tempfile
from unittest import TestCase

parent = Path("../multiset_one_miss_20261214")
sys.path.insert(0, str(Path("../multiset_joint_counts_20261214").resolve()))
from test_joint import load, read_prices, walk


sys.path.insert(0, str(parent.resolve()))
from test_one_miss import conditional


def classes(candidates, common, masks):
    def sites(pack):
        return set().union(*(common[i] for i in pack))

    assert sites([6, 15]) == sites([7, 14])
    base = sites([17]) | {67, 86, 115, 196, 199, 268, 291}
    edge = sites([9, 15, 17]) | {67, 291}
    counts = []
    for f in range(6, 12):
        pairs = [(p, n) for p, n, t in candidates if t == f]
        groups = {(frozenset(sites(p)), n) for p, n in pairs}
        counts.append((len(pairs), len(groups)))
        overlap = set.intersection(*(sites(p) for p, n in pairs))
        endpoint = f in (6, 11)
        assert overlap == (edge if endpoint else base)
        assert len(overlap) == (17 if endpoint else 12)
        assert sum((masks[i] & 7475).bit_count() for i in overlap) == (28 if endpoint else 20)
        if endpoint:
            for p, n in pairs:
                q = set(p)
                if 7 in q:
                    assert 14 in q
                    q = (q - {7, 14}) | {6, 15}
                assert sites(q) == sites(p)
                assert {9, 15, 17} <= q and len(q & {8, 19}) == 1
    assert counts == [(8, 5), (18, 14), (23, 19), (29, 25), (28, 24), (11, 9)]


def classify(trees, tables, masks, common, packs):
    with (parent / "ledger.csv").open() as stream:
        intervals = [(tuple(map(int, r["pack"].split())), int(r["n"]), int(r["lo"]), int(r["hi"]))
                     for r in csv.DictReader(stream)]
    assert len({(p, n) for p, n, *_ in intervals}) == len(intervals) == 29
    assert len({p for p, *_ in intervals}) == 19
    candidates = {(p, n, f) for p, n, lo, hi in intervals for f in range(lo, hi+1)}
    assert len(candidates) == 123
    seen = set()
    results = {}
    batches = {case: {} for case in ("H", "E")}
    for key, n, f, branches in trees:
        p = tuple(key)
        assert type(n) is int and type(f) is int
        assert p in packs and (p, n, f) in candidates
        candidates.remove((p, n, f))
        r = 20 - len(p) - n
        spare = 18 - n - 2*r
        assert r == spare == 1 and set(branches) == {"H", "E"}
        for mode, tree in branches.items():
            previous = seen.copy()
            gap = walk(tree, tables, masks, [common[i] for i in p],
                       {(0, 0): (0, n), (-2, 0): (0, f)}, seen)
            leaves = seen - previous
            batches[mode].update({tag: tables[tag] for tag in sorted(leaves)})
            results[p, n, f, mode] = len(leaves), gap
    assert seen == set(tables)
    assert {m: len(b) for m, b in batches.items()} == {"H": 21, "E": 49}
    assert len(trees) == 6 and len(results) == 12 and len(candidates) == 117
    output = ["pack,n,lo,hi"]
    for p, n, lo, hi in intervals:
        values = {f for q, m, f in candidates if (q, m) == (p, n)}
        assert values == set(range(min(values), max(values)+1))
        output.append(f"{' '.join(map(str, p))},{n},{min(values)},{max(values)}")
    assert len(output) == 30 and len({p for p, _, _ in candidates}) == 19
    assert {f for _, _, f in candidates} == set(range(6, 12))
    for p, n, f in candidates:
        if 16 in p and (len(p) == 5 or 14 in p):
            assert 8 <= f <= (10 if len(p) == 5 else 9)
        if len(p) == 5 and p[0] in (0, 1):
            assert f >= 7
            if n == 14:
                assert 9 <= f <= 10
    classes(candidates, common, masks)
    return "\n".join(output)+"\n", results, batches


def test_endpoint_sites(root):
    masks, common, packs, occupied = load(root)
    trees = json.loads(Path("trees.json").read_text())
    with tempfile.TemporaryDirectory() as tmp:
        tables = read_prices(Path(tmp), masks)
        args = masks, common, packs
        ledger, results, batches = classify(trees, tables, *args)
        assert Path("ledger.csv").read_text() == ledger
        for key, row in results.items():
            print(key, row, flush=True)
        reject = TestCase().assertRaises
        with reject(AssertionError):
            classify(trees[:-1], tables, *args)
        with reject(AssertionError):
            classify(trees + trees[:1], tables, *args)
        bad = deepcopy(trees)
        del next(row[3] for row in bad if "H" in row[3])["E"]
        with reject(AssertionError):
            classify(bad, tables, *args)
        bad = deepcopy(trees)
        next(row for row in bad if "H" in row[3])[1] = 14
        with reject(AssertionError):
            classify(bad, tables, *args)
        bad = deepcopy(tables)
        term = next(v for t in bad.values() for v in t["adjust"]
                    if v[:2] not in ([0, 0], [-2, 0]) and v[2])
        term[2] *= -1
        with reject(AssertionError):
            classify(trees, bad, *args)
        with ProcessPoolExecutor(max_workers=2) as executor:
            jobs = []
            jobs.extend(executor.submit(conditional, root, masks, batches[m], occupied, m)
                        for m in ("H", "E"))
            for job in jobs:
                job.result()
    print(len(trees), "exclusions,", len(tables), "schedules, five controls passed")


if __name__ == "__main__":
    if not __debug__:
        raise RuntimeError("checks require assertions")
    test_endpoint_sites(Path(sys.argv[1]))
