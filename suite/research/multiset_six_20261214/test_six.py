"""Replay degree-nine projections, two-fiber extensions and pack exclusions."""
from collections import Counter, defaultdict
import csv
from functools import lru_cache
from itertools import product
import json
from pathlib import Path
import subprocess
import sys
import tempfile

forced = Path("../multiset_forced_20261214")
joint = Path("../multiset_joint_20261214")
sys.path.insert(0, str(forced.resolve()))
from test_forced import L, bits, files, prove, read_prices, seven_large


def generic(masks, prices, k):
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
        if h == 0 and scope & 516 and scope & 200:
            continue  # Explicit high streams
        if k == 3 and h >= 3:
            continue  # At most one extra miss
        a, b = scope & 4331, scope & 3860
        base = prices["fee", 0] + sum(prices["miss", bit] for bit in bits(8191 ^ scope))
        charge = base + cheapest(a, a, 4130) + cheapest(b, b, 2320)
        # Six large selections still need the high-row inequality here.
        # Their low-row inequalities are checked separately.
        assert charge >= (prices["unit", 0] if h >= 3 else 0), (scope, charge)


def check_streams(root, jobs, streams):
    for i in range(0, len(jobs), 8):
        batch = jobs[i:i+8]
        lines = [str(len(batch)), *batch]
        lines.extend(f"{low} {n} {path}" for path, n, low in streams)
        subprocess.run([root / "stream", root / "parent/masks"],
                       input="\n".join(lines) + "\n", text=True, check=True)


def verify(root, masks, tables):
    groups = defaultdict(list)
    for line in (root / "parent/low.txt").read_text().splitlines():
        s, *sites = map(int, line.split())
        if s == L:
            continue
        assert (s & L).bit_count() == 7
        groups[s].append(sites)
    assert sum(map(len, groups.values())) == 113871
    assert all(not (m & 588 and m & L) for m in masks)
    jobs, shifted = [], []
    for table in tables.values():
        k, path, rows = table["k"], table["path"], table["rows"]
        prices = {(a, b): x for a, b, x in rows}
        assert len(prices) == len(rows)
        assert all(abs(x) <= 10**9 for x in prices.values())
        assert all(x >= 0 for (i, _), x in prices.items() if i.isdigit())
        generic(masks, prices, k)
        seven_large(table, masks, groups)
        jobs.append(f"{k} 0 {path}")
        delta = min([0] + [prices.get((str(i), b), 0) - prices["miss", b]
                           for i, m in enumerate(masks) for b in bits(m & 588)])
        adjusted = path.with_suffix(".shift")
        adjusted.write_text("".join(f"{a} {b} {x + delta * (a == 'fee')}\n"
                                    for a, b, x in rows))
        shifted.append(f"{k} 0 {adjusted}")

    inputs = files(root)
    for a, counts in [(4, [10802, 75806, 5486, 11096, 5811, 8188, 11278, 13743]),
                      (8, [1059, 16073, 439, 1115, 188, 178, 1087, 99])]:
        inputs.extend((root / f"direct{a}-{i}", n, 1) for i, n in enumerate(counts))
    check_streams(root, jobs, inputs)
    sizes = [626059, 112650, 416995, 713790, 267460, 424619, 344864, 456095]
    check_streams(root, shifted, [(root / f"six{i}", n, 1) for i, n in enumerate(sizes)])


def classify(root, tables):
    masks = list(map(int, (root / "parent/masks").read_text().split()))
    common = [frozenset(map(int, line.split())) for line in
              (root / "parent/7475").read_text().splitlines()[:-1]]
    assert len(common) == 20

    assert common[14] == {86, 93, 115, 196, 268}
    assert common[15] == {86, 115, 196, 259, 268}

    def signature(pack):
        sites = frozenset().union(*(common[i] for i in pack))
        assert len(sites) == sum(len(common[i]) for i in pack)
        return len(pack), sites

    classes = defaultdict(list)
    with (forced / "ledger.csv").open() as source:
        for r in csv.DictReader(source):
            if not r["exclusion"]:
                pack = tuple(map(int, r["pack"].split()))
                classes[signature(pack)].append(pack)
    for rep, _ in json.loads((joint / "trees.json").read_text()):
        classes.pop(signature(rep))
    assert sum(map(len, classes.values())) == 50 and len(classes) == 46

    used = set()
    for rep, tree in json.loads(Path("trees.json").read_text()):
        group = classes.pop(signature(rep))
        assert tuple(rep) in group
        margins = {prove(tree, tables, masks, [common[i] for i in pack], {}, used)
                   for pack in group}
        assert len(margins) == 1
        print("excluded", group, margins.pop(), flush=True)
    assert used == set(tables)
    packs = sorted((p for group in classes.values() for p in group), key=lambda p: (len(p), p))
    for pack in packs:
        assert len(pack) in (4, 5)
        assert 17 in pack
        assert len({8, 19}.intersection(pack)) == len({14, 15}.intersection(pack)) == 1
    assert frozenset.intersection(*(s for _, s in classes)) == {
        3, 30, 67, 86, 115, 196, 211, 225, 268, 277, 291}
    # Each of the four base triples admits the same four single additions
    # and the same four cross-pair additions in this necessary test.
    regular = set()
    for a, b in product((8, 19), (14, 15)):
        for extra in [(0,), (1,), (9,), (16,), *product((0, 1), (9, 16))]:
            regular.add(tuple(sorted((a, b, 17, *extra))))
    assert len(regular) == 32
    assert set(packs) == regular | {
        (3, 15, 16, 17, 19),
        (6, 8, 9, 15, 17), (6, 9, 15, 17, 19),
        (7, 8, 9, 14, 17), (7, 9, 14, 17, 19)}
    assert Path("remaining.txt").read_text() == "".join(
        " ".join(map(str, p)) + "\n" for p in packs)
    print("packs", Counter(map(len, packs)), "classes", Counter(k for k, _ in classes),
          "schedules", len(tables), flush=True)


def test_six(root):
    masks = list(map(int, (root / "parent/masks").read_text().split()))
    with tempfile.TemporaryDirectory() as tmp:
        tables = read_prices(Path(tmp), masks)
        classify(root, tables)
        verify(root, masks, tables)
    print("all schedules checked")


if __name__ == "__main__":
    if not __debug__:
        raise RuntimeError("checks need assertions")
    test_six(Path(sys.argv[1]))
