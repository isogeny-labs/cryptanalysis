"""Replay the three signed prices on every surviving common pack."""
from pathlib import Path
import sys
import tempfile

from omissions import I, allowed, check, classify

parent = Path("../multiset_seven_high_20261214")
sys.path.insert(0, str(parent.resolve()))
from test_high import prove, read_prices, verify

LIMITS = {"fiber7": (128, 7), "fiber3": (8, 3), "fiber6": (64, 3)}


def quotas(masks, common, packs, tables):
    assert set(tables) == set(LIMITS)
    for tag, (bit, limit) in LIMITS.items():
        table = tables[tag]
        ((b, t, x),) = table["adjust"]
        assert (b, t) == (0, bit) and x < 0
        assert table["k"] == 5 and table["bonus"] == 0
        gaps = []
        for pack in packs:
            # No common rows are priced in the streams. Substitute the
            # actual pack size when subtracting its rows from the budget.
            row = dict(table, k=len(pack))
            gaps.append(prove(tag, {tag: row}, masks, [common[j] for j in pack],
                              {(0, bit): (-1, limit)}, set()))
        print(tag, x, limit, max(gaps), flush=True)


def examples(raw):
    for branch in (".", "alternate"):
        path = Path("../multiset_completion_20261214") / branch / "assignments.txt"
        first, *entries = [list(map(int, line.split())) for line in path.read_text().splitlines()]
        for group in [(1, 5, 12), (4, 8, 11)]:
            masks = [sum(i for i, b in zip(I, group) if x >> b & 1) for x in raw]
            omit = {i: first[b] for i, b in zip(I, group)}
            rows = [{i: r[b] for i, b in zip(I, group) if r[b] >= 0} for r in entries]
            check(masks, omit, rows)
            o = {i: masks[x] for i, x in omit.items()}
            assert allowed(o)
            print(branch, group, tuple(omit.values()), tuple(o.values()))


def replay(root):
    masks = list(map(int, (root / "parent/masks").read_text().split()))
    assert len(masks) == 295
    examples(masks)
    classify(masks, (1, 5, 12), 13)
    classify(masks, (4, 8, 11), 12)
    common = [set(map(int, line.split())) for line in
              (root / "parent/7475").read_text().splitlines()[:-1]]
    packs = [tuple(map(int, line.split())) for line in
             (parent / "remaining.txt").read_text().splitlines()]
    assert len(common) == 20 and len(set(packs)) == len(packs) == 35
    assert {len(p) for p in packs} == {4, 5}
    occupied = set.intersection(*(set.union(*(common[i] for i in p)) for p in packs))
    assert len(occupied) == 11
    with tempfile.TemporaryDirectory() as tmp:
        tables = read_prices(Path(tmp), masks)
        quotas(masks, common, packs, tables)
        verify(root, masks, tables, occupied)
    print("checked all 105 residuals and three schedules")


if __name__ == "__main__":
    if not __debug__:
        raise RuntimeError("checks need assertions")
    replay(Path(sys.argv[1]))
