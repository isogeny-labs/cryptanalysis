"""Recheck every signed price and intersect its integer bounds on each pack."""
from collections import Counter, defaultdict
import csv
from pathlib import Path
import subprocess
import sys
import tempfile

parent = Path("../multiset_seven_high_20261214")
sys.path.insert(0, str(parent.resolve()))
from test_high import L, bits, check_streams, files, generic, read_prices, seven_large
from test_forced import residual, scale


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
        assert k == 5 and not table["adjust"]
        assert table["bonus"] in (-scale, scale)
        jobs.append(f"{k} {table['bonus']} {path}")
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


def interval(masks, rows, tables):
    assert sum(map(len, rows)) == len(set().union(*rows))
    lower, upper = [], []
    for tag, table in tables.items():
        gap = residual(table["path"], masks, rows, 20)
        if table["bonus"] == scale:
            lower.append((-(gap // scale), tag, gap))
        else:
            assert table["bonus"] == -scale
            upper.append((gap // scale, tag, gap))
    assert lower and upper
    return max(lower), min(upper)


def classify(root, masks, tables):
    common = [set(map(int, line.split())) for line in
              (root / "parent/7475").read_text().splitlines()[:-1]]
    packs = [tuple(map(int, line.split())) for line in
             (parent / "remaining.txt").read_text().splitlines()]
    assert len(common) == 20 and len(set(packs)) == len(packs) == 35
    assert Counter(map(len, packs)) == {4: 15, 5: 20}
    occupied = set.intersection(*(set.union(*(common[i] for i in p)) for p in packs))
    assert len(occupied) == 11
    with Path("../multiset_forced_20261214/ledger.csv").open() as source:
        old = {r["pack"]: (int(r["F_min"]), int(r["F_max"])) for r in csv.DictReader(source)
               if r["F_min"] and r["F_max"]}
    before, after = Counter(), Counter()
    ledger = ["pack,min_F,max_F,lower_table,lower_residual,upper_table,upper_residual"]
    remaining, excluded, bounds = [], [], {}
    for p in packs:
        rows = [common[i] for i in p]
        (lo, a, x), (hi, b, y) = interval(masks, rows, tables)
        name = " ".join(map(str, p))
        a0, b0 = old[name]
        assert a0 <= lo and hi <= b0
        before[len(p)] += b0 - a0 + 1
        after[len(p)] += max(0, hi - lo + 1)
        ledger.append(f"{name},{lo},{hi},{a},{x},{b},{y}")
        if lo > hi:
            excluded.append(p)
            assert x + y < 0
        else:
            remaining.append(name)
            bounds[p] = (lo, hi)
    assert set(excluded) == {tuple(sorted((i, j, 14, 17))) for i in (0, 1) for j in (8, 19)}
    assert len(bounds) == 31 and bounds[1, 8, 15, 17] == (9, 9)
    for k, lower, upper in [(4, 5, 12), (5, 5, 11)]:
        pairs = [v for p, v in bounds.items() if len(p) == k]
        assert min(x for x, _ in pairs) == lower and max(y for _, y in pairs) == upper
    assert before == {4: 157, 5: 220} and sum(after.values()) == 157
    assert len(tables) == 31 and scale == 1000000
    print("pack and count pairs", before, after)
    print(len(tables), "schedules", len(bounds), "remaining", flush=True)
    return occupied, "\n".join(ledger) + "\n", "\n".join(remaining) + "\n"


def test_counts(root):
    masks = list(map(int, (root / "parent/masks").read_text().split()))
    with tempfile.TemporaryDirectory() as tmp:
        tables = read_prices(Path(tmp), masks)
        occupied, ledger, remaining = classify(root, masks, tables)
        assert Path("bounds.csv").read_text() == ledger
        assert Path("remaining.txt").read_text() == remaining
        verify(root, masks, tables, occupied)
    print("all signed schedules checked")


if __name__ == "__main__":
    if not __debug__:
        raise RuntimeError("checks need assertions")
    test_counts(Path(sys.argv[1]))
