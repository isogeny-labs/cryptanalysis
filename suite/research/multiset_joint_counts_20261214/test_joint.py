"""Check joint integer restrictions on full selections and seven-large lows."""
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
        assert table["k"] == len(rows) in (4, 5) and table["bonus"] == 0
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
        if s == L:
            continue
        assert (s & L).bit_count() == 7
        groups[s].append(sites)
    assert sum(map(len, groups.values())) == 113871
    assert all(not (m & 588 and m & L) for m in masks)
    jobs = []
    high = [str(len(occupied)), str(len(tables)), *map(str, sorted(occupied))]
    for table in tables.values():
        k, path, rows = table["k"], table["path"], table["rows"]
        prices = {(a, b): x for a, b, x in rows}
        assert len(prices) == len(rows)
        assert all(abs(x) <= 10**9 for x in prices.values())
        assert all(x >= 0 for (i, _), x in prices.items() if i.isdigit())
        generic(masks, prices)
        seven_large(table, masks, groups)
        assert k in (4, 5) and table["bonus"] == 0
        bonus = full_price(table)
        assert abs(bonus) <= 10**9
        jobs.append(f"{k} {bonus} {path}")
        high.append(str(prices["fee", 0]))
        high.extend(str(prices["miss", b]) for b in bits(8191))
        high.extend(str(prices.get((str(i), b), 0))
                    for i, mask in enumerate(masks) for b in bits(mask))

    subprocess.run([root / "seven-high", root / "parent/ten"],
                   input=" ".join(high), text=True, check=True)
    with (root / "parent/nine").open() as source:
        subprocess.run([root / "seven-low", root, *(t["path"] for t in tables.values())],
                       stdin=source, check=True)

    inputs = files(root)
    for a, counts in [(4, [10802, 75806, 5486, 11096, 5811, 8188, 11278, 13743]),
                      (8, [1059, 16073, 439, 1115, 188, 178, 1087, 99])]:
        inputs.extend((root / f"direct{a}-{i}", n, 1) for i, n in enumerate(counts))
    check_streams(root, jobs, inputs)


def classify(trees, tables, masks, common, packs):
    with Path("../multiset_full_counts_20261214/bounds.csv").open() as stream:
        intervals = {tuple(map(int, row["pack"].split())):
                     (int(row["min_F"]), int(row["max_F"])) for row in csv.DictReader(stream)}
    signed = {name for name in tables if name.startswith("F")}
    assert len(signed) == 30
    candidates = set()
    for p in packs:
        k = len(p)
        assert k in (4, 5)
        lo, hi = intervals[p]
        candidates.update((p, n, f) for n in range(22 - 2*k, 20 - k)
                          for f in range(lo, hi + 1))
    assert len(candidates) == 404
    for tag in sorted(signed):
        t = tables[tag]
        (a, b, x), (c, d, y) = t["adjust"]
        assert (a, b, c, d) == (0, 0, -2, 0) and abs(y) == 10**6
        assert t["k"] == 5 and abs(x) <= 10**9
        gaps = {p: residual(t["path"], masks, [common[i] for i in p], 20) for p in packs}
        candidates = {(p, n, f) for p, n, f in candidates if gaps[p] + x*n + y*f >= 0}
    assert len(candidates) == 256
    used = signed.copy()
    for targets, n, tree in trees:
        leaves = None
        assert type(n) is int and targets
        for key in targets:
            p = tuple(key)
            excluded = {(q, m, f) for q, m, f in candidates if (q, m) == (p, n)}
            assert excluded
            seen = set()
            gap = walk(tree, tables, masks, [common[i] for i in p], {(0, 0): (0, n)}, seen)
            assert not seen & used and (leaves is None or leaves == seen)
            leaves = seen
            candidates -= excluded
            print(p, n, len(seen), gap, flush=True)
        used.update(leaves)
    assert used == set(tables) and len(used) == 211
    by_count = defaultdict(set)
    for p, n, f in candidates:
        by_count[p, n].add(f)
    remaining = [p for p in packs if any(q == p for q, _ in by_count)]
    assert set(packs) - set(remaining) == {tuple(sorted([i, j, 14, 16, 17]))
                                          for i in (0, 1) for j in (8, 19)} | {
                                              (i, 8, *pair, 17) for i in (0, 1)
                                              for pair in ((9, 14), (15, 16))}
    assert (len(remaining), len(by_count), len(candidates)) == (19, 40, 206)
    assert len({(p, f) for p, _, f in candidates}) == 117
    ledger = ["pack,n,lo,hi"]
    for (p, n), values in sorted(by_count.items(), key=lambda v: (len(v[0][0]), v[0])):
        lo, hi = min(values), max(values)
        assert values == set(range(lo, hi + 1))
        ledger.append(f"{' '.join(map(str, p))},{n},{lo},{hi}")
    return "\n".join(ledger) + "\n", "".join(" ".join(map(str, p)) + "\n" for p in remaining)


def test_joint(root):
    masks, common, packs, occupied = load(root)
    with tempfile.TemporaryDirectory() as tmp:
        tables = read_prices(Path(tmp), masks)
        ledger, remaining = classify(json.loads(Path("trees.json").read_text()),
                                     tables, masks, common, packs)
        assert Path("ledger.csv").read_text() == ledger
        assert Path("remaining.txt").read_text() == remaining
        verify(root, masks, tables, occupied)
    print("19 common packs, 40 count intervals, 206 triples")


if __name__ == "__main__":
    if not __debug__:
        raise RuntimeError("checks need assertions")
    test_joint(Path(sys.argv[1]))
