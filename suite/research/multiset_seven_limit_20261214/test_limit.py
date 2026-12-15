"""Conditional upper bounds on the number of lows serving seven large fibers."""
from collections import defaultdict
import json
from pathlib import Path
import sys
import tempfile

previous = Path("../multiset_site_199_20261214")
sys.path.insert(0, str(previous.resolve()))
from test_site import consequences, coverage, inputs, prove, read_prices, verify
sys.path.insert(0, str(Path("../multiset_full_counts_20261214").resolve()))
from test_counts import residual, scale, seven_large, verify as verify_signed


def load(root):
    masks, common, old = inputs(root)
    occupied = frozenset.intersection(*coverage(old, common).values())
    packs = [tuple(map(int, line.split())) for line in
             (previous / "remaining.txt").read_text().splitlines()]
    assert len(occupied) == 11 and set(packs) < set(old)
    assert consequences(common, packs) == occupied | {199}
    return masks, common, packs, occupied


def endpoints(trees, tables, masks, common, packs):
    # Count only low entries serving seven large fibers. At the endpoint
    # all 20 - k noncommon lows are counted, regardless of small selections.
    gaps, used = {}, set()
    for k, r, t, tree in trees:
        targets = [p for p in packs if len(p) == k and r in p and (t == 0 or t in p)]
        assert targets
        leaves = None
        for p in targets:
            assert p not in gaps
            tags = set()
            gaps[p] = prove(tree, tables, masks, [common[i] for i in p],
                            {(0, 0): (-1, 20 - k)}, tags)
            assert leaves is None or leaves == tags
            leaves = tags
        assert not used & leaves
        used.update(leaves)
    assert used == set(tables) and len(used) == 25
    assert set(packs) - gaps.keys() == {(8, 9, 15, 17), (9, 15, 17, 19)}
    return gaps


def signed_bounds(tables, adjustments, masks, common, survivors):
    assert set(adjustments) == set(tables) and len(tables) == 4
    assert all(type(x) is int and x < 0 for x in adjustments.values())
    assert {t["bonus"] for t in tables.values()} == {-scale, scale}
    result = {}
    for p in survivors:
        assert len(p) == 4
        bounds = defaultdict(list)
        for name, table in tables.items():
            gap = residual(table["path"], masks, [common[i] for i in p], 20)
            value = (gap + 16 * adjustments[name]) // scale
            bounds[table["bonus"]].append(value)
        result[p] = (-min(bounds[scale]), min(bounds[-scale]))
    assert result == {(8, 9, 15, 17): (7, 11), (9, 15, 17, 19): (8, 11)}
    return result


def verify_adjusted(root, masks, tables, occupied, adjustments):
    # The inherited signed check tests unadjusted seven-large low prices.
    # Repeat that part at the stricter adjusted prices.
    verify_signed(root, masks, tables, occupied)
    groups = defaultdict(list)
    for line in (root / "parent/low.txt").read_text().splitlines():
        scope, *sites = map(int, line.split())
        if scope != 7475:
            assert (scope & 7475).bit_count() == 7
            groups[scope].append(sites)
    assert sum(map(len, groups.values())) == 113871
    for tag, table in tables.items():
        seven_large(dict(table, adjust=[[0, 0, adjustments[tag]]]), masks, groups)


def classify(tmp, root):
    masks, common, packs, occupied = load(root)
    prices = read_prices(tmp, masks)
    zero = {k: t for k, t in prices.items() if not t["bonus"]}
    signed = {k: t for k, t in prices.items() if t["bonus"]}
    trees = json.loads(Path("trees.json").read_text())
    gaps = endpoints(trees, zero, masks, common, packs)
    adjustments = json.loads(Path("adjustments.json").read_text())
    bounds = signed_bounds(signed, adjustments, masks, common, set(packs) - gaps.keys())
    ledger = ["pack,endpoint,largest_gap,min_full,max_full"]
    for p in packs:
        name = " ".join(map(str, p))
        suffix = f"{gaps[p]},," if p in gaps else f",{bounds[p][0]},{bounds[p][1]}"
        ledger.append(f"{name},{20 - len(p)},{suffix}")
    return "\n".join(ledger) + "\n", masks, occupied, zero, signed, adjustments


def test_limit(root):
    with tempfile.TemporaryDirectory() as tmp:
        ledger, masks, occupied, zero, signed, adjustments = classify(Path(tmp), root)
        assert Path("limits.csv").read_text() == ledger
        verify(root, masks, zero, occupied)
        verify_adjusted(root, masks, signed, occupied, adjustments)
    print("25 excluded endpoints, 2 conditional intervals")


if __name__ == "__main__":
    if not __debug__:
        raise RuntimeError("checks need assertions")
    test_limit(Path(sys.argv[1]))
