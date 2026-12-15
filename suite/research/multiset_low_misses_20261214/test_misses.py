"""Exclude the last cases where every low serves seven or eight large fibers."""
from collections import defaultdict
import csv
import json
from pathlib import Path
import subprocess
import sys
import tempfile

previous = Path("../multiset_seven_limit_20261214")
sys.path.insert(0, str(previous.resolve()))
from test_limit import load, read_prices, residual, seven_large
from test_high import L, bits, check_streams, files, generic


def walk(tree, tables, masks, rows, bounds, seen):
    if isinstance(tree, str):
        assert tree not in seen
        seen.add(tree)
        table = tables[tree]
        assert table["k"] == len(rows) == 4 and table["bonus"] == 0
        gap = residual(table["path"], masks, rows, 20)
        for a, b, x in table["adjust"]:
            sign, limit = bounds[a, b]
            assert sign * x >= 0 and abs(x) <= 10**9
            gap += limit * x
        assert gap < 0, (tree, gap)
        return gap
    a, b, q, left, right = tree
    assert all(type(v) is int for v in (a, b, q))
    assert (a, b) not in bounds
    if a == -2:
        assert b == 0  # Count entries selected on all thirteen fibers.
    elif a == -1:
        assert 0 <= b < len(masks)
    else:
        assert a in [0, *bits(L)] and b >= 0 and not b & ~716
    lo = walk(left, tables, masks, rows, {**bounds, (a, b): (1, q)}, seen)
    hi = walk(right, tables, masks, rows, {**bounds, (a, b): (-1, q + 1)}, seen)
    return max(lo, hi)


def full_price(table):
    # No common low is selected on all thirteen fibers. Only high
    # entries of scope 8191 receive this adjustment.
    return sum(x for a, b, x in table["adjust"] if (a, b) == (-2, 0))


def verify(root, masks, tables, occupied):
    groups = defaultdict(list)
    for line in (root / "parent/low.txt").read_text().splitlines():
        s, *sites = map(int, line.split())
        if s != L:
            assert (s & L).bit_count() == 7
            groups[s].append(sites)
    assert sum(map(len, groups.values())) == 113871
    jobs = []
    high = [str(len(occupied)), str(len(tables)), *map(str, sorted(occupied))]
    for table in tables.values():
        rows = table["rows"]
        prices = {(a, b): x for a, b, x in rows}
        assert len(prices) == len(rows)
        assert all(abs(x) <= 10**9 for x in prices.values())
        assert all(x >= 0 for (i, _), x in prices.items() if i.isdigit())
        assert prices["unit", 0] == 10**7
        # Under this hypothesis all noncommon lows are on the seven-large
        # list. Generic covers need only satisfy the high inequality.
        generic(masks, {**prices, ("unit", 0): 0})
        seven_large(table, masks, groups)
        bonus = full_price(table)
        assert abs(bonus) <= 10**9
        jobs.append(f"4 {bonus} {table['path']}")
        high.append(str(prices["fee", 0]))
        high.extend(str(prices["miss", b]) for b in bits(8191))
        high.extend(str(prices.get((str(i), b), 0))
                    for i, mask in enumerate(masks) for b in bits(mask))
    subprocess.run([root / "seven-high", root / "parent/ten"],
                   input=" ".join(high), text=True, check=True)
    streams = [record for record in files(root) if not record[2]]
    assert len(streams) == 8
    check_streams(root, jobs, streams)


def classify(trees, tables, masks, common, packs):
    with (previous / "limits.csv").open() as source:
        ledger = {tuple(map(int, r["pack"].split())): r for r in csv.DictReader(source)}
    assert set(ledger) == set(packs)
    targets = {p for p, r in ledger.items() if not r["largest_gap"]}
    assert len(trees) == len(targets) == 2
    seen, out = set(), {}
    for pack, tree in trees:
        p = tuple(pack)
        targets.remove(p)
        assert int(ledger[p]["endpoint"]) == 16
        before = len(seen)
        gap = walk(tree, tables, masks, [common[i] for i in p], {}, seen)
        out[p] = len(seen) - before, gap
    assert not targets and seen == set(tables)
    assert out == {(8, 9, 15, 17): (16, -30410), (9, 15, 17, 19): (45, -3296)}
    print("leaves and largest excess", out, flush=True)


def test_misses(root):
    masks, common, packs, occupied = load(root)
    with tempfile.TemporaryDirectory() as tmp:
        tables = read_prices(Path(tmp), masks)
        classify(json.loads(Path("trees.json").read_text()), tables, masks, common, packs)
        verify(root, masks, tables, occupied)
    print("every pack requires a low missing at least two large fibers")


if __name__ == "__main__":
    if not __debug__:
        raise RuntimeError("checks need assertions")
    test_misses(Path(sys.argv[1]))
