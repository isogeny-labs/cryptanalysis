"""Check the residual price trees, grouping packs by their actual debits."""
from collections import Counter, defaultdict
import csv
import json
from pathlib import Path
import sys
import tempfile

parent = Path("../multiset_forced_20261214")
sys.path.insert(0, str(parent.resolve()))
from test_forced import L, bits, prove, read_prices, verify


def mixed_rows(root, masks):
    """Membership sets for six or seven large selections and both small pairs."""
    rows = set()
    for path in [root / "parent/low.txt", *root.glob("l?-*-*")]:
        with path.open() as f:
            for line in f:
                s, *support = map(int, line.split())
                if s & 128 or not s & 516 or not s & 72:
                    continue
                h = 8 - (s & L).bit_count()
                assert h in (1, 2)
                use = frozenset((i, b) for i in support for b in bits(s & masks[i]))
                rows.add((h-1, use))
    assert Counter(d for d, use in rows) == {0: 16, 1: 98}
    return list(rows)


def check_mixed(options, sites, first):
    # Inside each family any two rows consume a common membership.
    # Keep a witness pair to check that the local upper bound is sharp.
    projected, special = [], []
    for d, use in options:
        large = {i for i, b in use if b & L}
        if sites & large:
            continue
        if large == first:
            projected.append((d, use))
        else:
            assert d == 1 and {i for i, b in use} in (
                {31, 37, 104, 160, 171, 281}, {37, 104, 119, 160, 254, 281})
            assert sum({b for i, b in use}) == 6970
            special.append((d, use))
    assert len(special) == 2
    assert len(projected) == (0 if sites & first else 56)
    for family in [special, projected]:
        for j, (_, use) in enumerate(family):
            assert all(use & other for _, other in family[j+1:])
    if projected:
        assert any(d == 0 and not use & other for d, use in projected
                   for _, other in special)


def test_joint(root):
    masks = list(map(int, (root / "parent/masks").read_text().split()))
    common = [frozenset(map(int, line.split())) for line in
              (root / "parent/7475").read_text().splitlines()[:-1]]
    assert len(common) == 20 and common[17] == {3, 30, 211, 225, 277}
    assert masks[93] == masks[259] == 1 << 10
    assert common[6] - {93} == common[7] - {259} == {1, 33, 131, 186}
    assert common[14] - {93} == common[15] - {259} == {86, 115, 196, 268}

    def signature(pack):
        # The fixed debit depends on K. The variable part depends only
        # on the union, since every common support serves exactly L.
        rows = [common[i] for i in pack]
        sites = frozenset().union(*rows)
        assert len(sites) == sum(map(len, rows))
        assert all(masks[i] & L for i in sites)
        return len(pack), sites

    classes = defaultdict(list)
    with (parent / "ledger.csv").open() as f:
        for row in csv.DictReader(f):
            if not row["exclusion"]:
                pack = tuple(map(int, row["pack"].split()))
                classes[signature(pack)].append(pack)
    assert sum(map(len, classes.values())) == 58
    used = set()
    with tempfile.TemporaryDirectory() as tmp:
        prices = read_prices(Path(tmp), masks)
        for rep, tree in json.loads(Path("trees.json").read_text()):
            group = classes.pop(signature(rep))
            assert tuple(rep) in group
            margins = {prove(tree, prices, masks, [common[i] for i in p], {}, used)
                       for p in group}
            assert len(margins) == 1
            print("excluded", group, margins.pop(), flush=True)
        assert used == set(prices) and len(used) == 141
        verify(root, masks, prices)

    # Project every seven-large row with two or more small selections.
    # Keep only the sites used on the large fibers, since common lows
    # consume no memberships on small fibers.
    cores = Counter()
    with (root / "parent/low.txt").open() as rows:
        for line in rows:
            scope, *support = map(int, line.split())
            if (scope & L).bit_count() != 7 or (scope & 716).bit_count() < 2:
                continue
            assert L & ~scope == 1 << 12 and (scope & 716).bit_count() == 2
            core = frozenset(i for i in support if masks[i] & scope & L)
            cores[core] += 1
    first = frozenset({156, 192, 79, 253})
    second = frozenset({180, 196, 238, 131})
    assert cores == {first: 12, second: 12}
    assert masks[156] & (L ^ (1 << 12)) == 3

    options = mixed_rows(root, masks)
    blocked = Counter()
    packs = Counter()
    both = Counter()
    for (k, sites), group in classes.items():
        assert {67, 291} <= sites and {93, 259} & sites
        assert sites & second
        check_mixed(options, sites, first)
        for pack in group:
            assert bool(sites & first) == (16 in pack)
            if 16 in pack:
                blocked[k] += 1
            assert {14, 15}.intersection(pack) or pack == (7, 9, 17, 19)
            if k == 3:
                assert pack in [(8, 15, 17), (15, 17, 19)]
            assert 17 in pack and len({8, 19}.intersection(pack)) == 1
            packs[k] += 1
            if {93, 259} <= sites:
                both[k] += 1
    counts = Counter(k for k, sites in classes)
    assert packs == {3: 2, 4: 24, 5: 24}
    assert counts == {3: 2, 4: 22, 5: 22}
    assert both == {4: 4, 5: 4}
    assert blocked == {4: 4, 5: 12}
    print("packs", packs, "classes", counts, "both", both)


if __name__ == "__main__":
    if not __debug__:
        raise RuntimeError("checks need assertions")
    test_joint(Path(sys.argv[1]))
