"""Test all minimum seven-large counts with support 14 in the joint ledger."""
from copy import deepcopy
import csv
import json
from pathlib import Path
import sys
import tempfile
from unittest import TestCase

parent = Path("../multiset_joint_counts_20261214")
sys.path.insert(0, str(parent.resolve()))
from test_joint import load, read_prices, verify, walk


def classify(trees, tables, masks, common, packs):
    with (parent / "ledger.csv").open() as stream:
        rows = [(tuple(map(int, r["pack"].split())), int(r["n"]), int(r["lo"]), int(r["hi"]))
                for r in csv.DictReader(stream)]
    assert {p for p, *_ in rows} == set(packs)
    assert len({(p, n) for p, n, *_ in rows}) == len(rows) == 40
    assert sum(hi - lo + 1 for p, n, lo, hi in rows) == 206
    assert all(len(p) in (4, 5) and 22 - 2*len(p) <= n <= 19 - len(p)
               and len({14, 15}.intersection(p)) == 1 and lo <= hi for p, n, lo, hi in rows)
    targets = {(p, n) for p, n, *_ in rows if 14 in p and n == 22 - 2*len(p)}
    assert len(targets) == len(trees) == 3
    seen, gaps = set(), {}
    for pack, n, tree in trees:
        p = tuple(pack)
        assert type(n) is int and (p, n) in targets and (p, n) not in gaps
        before = len(seen)
        gap = walk(tree, tables, masks, [common[i] for i in p], {(0, 0): (0, n)}, seen)
        gaps[p, n] = len(seen) - before, gap
    assert seen == set(tables) and len(seen) == 152
    assert gaps == {((9, 14, 17, 19), 14): (84, -1383),
                    ((7, 8, 9, 14, 17), 12): (18, -7058),
                    ((7, 9, 14, 17, 19), 12): (50, -2018)}
    kept = [row for row in rows if row[:2] not in targets]
    assert all(15 in p or n >= 23 - 2*len(p) for p, n, *_ in kept)
    assert sum(hi - lo + 1 for p, n, lo, hi in kept) == 195
    assert {p for p, *_ in kept} == set(packs)
    return "pack,n,lo,hi\n" + "".join(
        f"{' '.join(map(str, p))},{n},{lo},{hi}\n" for p, n, lo, hi in kept)


def test_support14(root):
    masks, common, earlier, occupied = load(root)
    packs = [tuple(map(int, line.split())) for line in (parent / "remaining.txt").read_text().splitlines()]
    assert len(set(packs)) == len(packs) == 19 and set(packs) < set(earlier)
    assert common[14] ^ common[15] == {93, 259}
    assert 93 in common[14] and 259 in common[15]
    trees = json.loads(Path("trees.json").read_text())
    with tempfile.TemporaryDirectory() as tmp:
        tables = read_prices(Path(tmp), masks)
        args = (masks, common, packs)
        assert classify(trees, tables, *args) == Path("ledger.csv").read_text()
        reject = TestCase().assertRaises
        with reject(AssertionError):
            classify(trees[:-1], tables, *args)
        wrong = deepcopy(trees)
        wrong[0][1] += 1
        with reject(AssertionError):
            classify(wrong, tables, *args)
        bad = deepcopy(tables)
        term = next(t for table in bad.values() for t in table["adjust"]
                    if t[:2] != [0, 0] and t[2])
        term[2] *= -1
        with reject(AssertionError):
            classify(trees, bad, *args)
        verify(root, masks, tables, occupied)
    print("152 schedules, 37 intervals, 195 candidates, three controls passed")


if __name__ == "__main__":
    if not __debug__:
        raise RuntimeError("checks need assertions")
    test_support14(Path(sys.argv[1]))
