"""Verify count exclusions under the final miss split by exact charges."""
from collections import defaultdict
from functools import lru_cache
import subprocess
from copy import deepcopy
from concurrent.futures import ProcessPoolExecutor
import csv
import json
from pathlib import Path
import sys
import tempfile
from unittest import TestCase

parent = Path("../multiset_full_interval_20261214")
sys.path.insert(0, str(Path("../multiset_joint_counts_20261214").resolve()))
from test_joint import load, read_prices, walk, verify


from test_joint import L, bits, check_streams, files, seven_large, full_price


def generic(masks, prices, mode):
    """Cover both components, including a heavy membership in each (#2888)."""
    assert all(not (m & 4331 and m & 3860) for m in masks)

    @lru_cache(None)
    def cost(i, hit):
        return sum(prices.get((str(i), b), 0) for b in bits(hit))

    @lru_cache(None)
    def cheapest(scope, left, heavy):
        if not left:
            return 10**15 if heavy else 0
        least = 10**15
        for i, m in enumerate(masks):
            hit = m & scope
            if not hit & (left & -left) or hit & ~left:
                continue
            met = (m & heavy).bit_count() >= 2 and hit & heavy
            rest = cheapest(scope, left ^ hit, 0 if met else heavy)
            least = min(least, cost(i, hit) + rest)
        return least

    for scope in range(8192):
        h = 8 - (scope & L).bit_count()
        if h not in (0, 1 if mode == "H" else 3):
            continue
        if h == 0 and scope & 516 and scope & 200:
            continue  # Explicit high streams
        if h == 1 and scope & 128 and (scope & 588).bit_count() >= 3:
            continue  # high.cpp checks all 40 scopes
        a, b = scope & 4331, scope & 3860
        base = prices["fee", 0] + sum(prices["miss", bit] for bit in bits(8191 ^ scope))
        charge = base + cheapest(a, a, 4130) + cheapest(b, b, 2320)
        # The only generic low in either case has five selections.
        # Six-selection lows are explicit in the streams.
        assert charge >= (prices["unit", 0] if h >= 3 else 0), (scope, charge)


def conditional(root, masks, tables, occupied, mode):
    assert mode in ("H", "E")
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
        generic(masks, prices, mode)
        seven_large(table, masks, groups)
        assert k in (4, 5) and table["bonus"] == 0
        bonus = full_price(table)
        assert abs(bonus) <= 10**9
        jobs.append(f"{k} {bonus} {path}")
        high.append(str(prices["fee", 0]))
        high.extend(str(prices["miss", b]) for b in bits(8191))
        high.extend(str(prices.get((str(i), b), 0))
                    for i, mask in enumerate(masks) for b in bits(mask))

    if mode == "H":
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


def classes(candidates, common, masks):
    groups = {}
    for p, n, f in candidates:
        used = [(i, b) for j in p for i in common[j] for b in range(13)
                if masks[i] & 7475 & (1 << b)]
        assert len(used) == len(set(used)) == 8 * len(p)
        groups.setdefault((frozenset(used), n, f), []).append(p)
    assert len(groups) == 102
    assert sum(len(v) == 2 for v in groups.values()) == 21
    for group in groups.values():
        if len(group) > 1:
            a, b = group
            assert set(a) ^ set(b) == {6, 7, 14, 15}


def classify(trees, tables, masks, common, packs):
    with (parent / "ledger.csv").open() as stream:
        intervals = [(tuple(map(int, r["pack"].split())), int(r["n"]), int(r["lo"]), int(r["hi"]))
                     for r in csv.DictReader(stream)]
    assert len({(p, n) for p, n, *_ in intervals}) == len(intervals) == 29
    assert len({p for p, *_ in intervals}) == 19
    candidates = {(p, n, f) for p, n, lo, hi in intervals for f in range(lo, hi+1)}
    assert len(candidates) == 140
    seen = set()
    results = {}
    batches = {case: {} for case in ("plain", "H", "E")}
    for key, n, f, branches in trees:
        p = tuple(key)
        assert type(n) is int and type(f) is int
        assert p in packs and (p, n, f) in candidates
        candidates.remove((p, n, f))
        r = 20 - len(p) - n
        spare = 18 - n - 2*r
        if set(branches) != {"plain"}:
            assert r == spare == 1 and set(branches) == {"H", "E"}
        for mode, tree in branches.items():
            previous = seen.copy()
            gap = walk(tree, tables, masks, [common[i] for i in p],
                       {(0, 0): (0, n), (-2, 0): (0, f)}, seen)
            leaves = seen - previous
            batches[mode].update({tag: tables[tag] for tag in sorted(leaves)})
            results[p, n, f, mode] = len(leaves), gap
    assert seen == set(tables)
    assert {m: len(b) for m, b in batches.items()} == {"plain": 45, "H": 53, "E": 40}
    assert len(trees) == 17 and len(results) == 22 and len(candidates) == 123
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


def test_one_miss(root):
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
        with ProcessPoolExecutor(max_workers=3) as executor:
            jobs = [executor.submit(verify, root, masks, batches["plain"], occupied)]
            jobs.extend(executor.submit(conditional, root, masks, batches[m], occupied, m)
                        for m in ("H", "E"))
            for job in jobs:
                job.result()
    print(len(trees), "exclusions,", len(tables), "schedules, five controls passed")


if __name__ == "__main__":
    if not __debug__:
        raise RuntimeError("checks require assertions")
    test_one_miss(Path(sys.argv[1]))
