"""Verify four exclusions before deriving the new compulsory site."""
from collections import Counter
import csv
import json
from pathlib import Path
import sys
import tempfile

previous = Path("../multiset_full_counts_20261214")
sys.path.insert(0, str(Path("../multiset_seven_high_20261214").resolve()))
from test_high import prove, read_prices, verify
sys.path.insert(0, str(Path("../multiset_packing_20261214").resolve()))
from test_packing import domains


def coverage(packs, common):
    sites = {}
    for p in packs:
        rows = [common[i] for i in p]
        union = frozenset().union(*rows)
        assert len(union) == sum(map(len, rows))
        sites[p] = union
    return sites


def exclude(tree, tables, masks, common, packs):
    targets = {tuple(sorted((i, j, 15, 17))) for i in (0, 1) for j in (8, 19)}
    assert len(tables) == 17 and targets <= set(packs)
    for p in sorted(targets):
        used = set()
        worst = prove(tree, tables, masks, [common[i] for i in p], {}, used)
        assert used == set(tables)
        assert worst == (-7665 if 8 in p else -7666)
        print("excluded", p, worst, flush=True)
    return [p for p in packs if p not in targets]


def consequences(common, remaining):
    assert Counter(map(len, remaining)) == {4: 7, 5: 20}
    sites = coverage(remaining, common)
    assert len(set(sites.values())) == 25
    assert common[9] & common[16] == {199}
    for p in remaining:
        assert 17 in p
        for pair in ({8, 19}, {9, 16}, {14, 15}):
            assert len(pair.intersection(p)) == 1
        assert len({0, 1, 6, 7}.intersection(p)) == len(p) - 4
    required = frozenset.intersection(*sites.values())
    assert required == {3, 30, 67, 86, 115, 196, 199, 211, 225, 268, 277, 291}
    assert frozenset.intersection(*(s for p, s in sites.items() if len(p) == 5)) == required | {33}
    return required


def inputs(root):
    points, masks = domains()
    assert masks == list(map(int, (root / "parent/masks").read_text().split()))
    assert points[199] == (8, 12, 0) and masks[199] == 1 << 10
    common = [set(map(int, line.split())) for line in
              (root / "parent/7475").read_text().splitlines()[:-1]]
    packs = [tuple(map(int, line.split())) for line in
             (previous / "remaining.txt").read_text().splitlines()]
    assert len(common) == 20 and len(set(packs)) == len(packs) == 31
    return masks, common, packs


def test_site(root):
    masks, common, packs = inputs(root)
    occupied = frozenset.intersection(*coverage(packs, common).values())
    assert len(occupied) == 11 and 199 not in occupied
    with tempfile.TemporaryDirectory() as tmp:
        tables = read_prices(Path(tmp), masks)
        tree = json.loads(Path("tree.json").read_text())
        remaining = exclude(tree, tables, masks, common, packs)
        verify(root, masks, tables, occupied)
    assert consequences(common, remaining) == occupied | {199}
    with (previous / "bounds.csv").open() as source:
        counts = {tuple(map(int, r["pack"].split())): int(r["max_F"]) - int(r["min_F"]) + 1
                  for r in csv.DictReader(source)}
    assert {p for p in counts if counts[p] > 0} == set(packs)
    assert sum(counts[p] for p in packs) == 157
    assert sum(counts[p] for p in remaining) == 150
    assert Path("remaining.txt").read_text() == "".join(
        " ".join(map(str, p)) + "\n" for p in remaining)
    print("27 packs, 25 unions, 150 count pairs, site 199 required")


if __name__ == "__main__":
    if not __debug__:
        raise RuntimeError("checks need assertions")
    test_site(Path(sys.argv[1]))
