"""Replay residual costs and splits on counts of seven-large low rows."""
from collections import Counter, defaultdict
from pathlib import Path
import csv
import json
import subprocess
import sys
import tempfile

previous = Path("../multiset_nineteen_20261214")
sys.path.insert(0, str(previous.resolve()))
from test_nineteen import L, bits, check, high_files, residual, scale


def files(root):
    w = root / "parent"
    # low.txt is checked separately, including the conditional prices.
    inputs = high_files(w)[1:]
    for name, n in zip(("h4-8", "h4-64", "h512-8", "h512-64"),
                       (2763600, 2802332, 2799725, 2771250)):
        inputs.append((root / name, n, 0))
    inputs.extend((w / f"pair{i}", n, 1) for i, n in enumerate([116166, 2011153, 114368, 3887787]))
    inputs.extend((w / f"base{i}", n, 1) for i, n in enumerate([
        1857651, 210646, 1455312, 1558504, 627224, 655229, 806425, 685015]))
    for i in range(8):
        for a in (4, 512):
            for b in (8, 64):
                n = 0 if i in (3, 7) else 4 + 2 * int((i, a, b) == (1, 512, 8))
                inputs.append((root / f"l{i}-{a}-{b}", n, 1))
    return inputs


def read_prices(tmp, masks):
    prices = {}
    lines = iter(Path("charges.txt").read_text().splitlines())
    for i, line in enumerate(lines):
        tag, *fields = line.split()
        k, bonus, unit, fee, *events = map(int, fields)
        assert tag not in prices and k in (3, 4, 5)
        assert bonus in (0, scale, -scale) and not (events and bonus)
        assert len(events) % 3 == 0 and 0 < unit <= 10**9
        adjust = [events[j:j+3] for j in range(0, len(events), 3)]
        rows = [("unit", 0, unit), ("fee", 0, fee)]
        for bit in bits(8191):
            miss, *coeff = map(int, next(lines).split())
            rows.append(("miss", bit, miss))
            sites = [j for j, mask in enumerate(masks) if mask & bit]
            assert len(sites) == len(coeff)
            rows.extend((str(j), bit, c) for j, c in zip(sites, coeff) if c)
        path = tmp / f"table{i}"
        path.write_text("".join(f"{a} {b} {v}\n" for a, b, v in rows))
        prices[tag] = dict(tag=tag, k=k, bonus=bonus, adjust=adjust, path=path, rows=rows)
    return prices


def seven_large(p, masks, groups):
    price = {(a, b): v for a, b, v in p["rows"]}
    site_adjust = Counter()
    for b, t, x in p["adjust"]:
        if b == -1:
            site_adjust[t] += x
    for s, rows in groups.items():
        adjustment = sum(x for b, t, x in p["adjust"] if b >= 0 and not (s & b) and s & t == t)
        charge = price["fee", 0] + adjustment
        charge += sum(price.get(("miss", b), 0) for b in bits(8191 ^ s))
        need = price["unit", 0] - charge
        site = [site_adjust[i] + sum(price.get((str(i), b), 0) for b in bits(s & r)) for i, r in enumerate(masks)]
        assert all(sum(site[i] for i in row) >= need for row in rows), (p["tag"], s)


def verify(root, masks, prices):
    groups = defaultdict(list)
    w = root / "parent"
    for line in (w / "low.txt").read_text().splitlines():
        s, *row = map(int, line.split())
        if s == L:
            continue  # These have already been subtracted from the budget.
        assert (s & L).bit_count() == 7
        groups[s].append(row)
    assert sum(map(len, groups.values())) == 113891 - 20
    jobs = []
    for p in prices.values():
        check(masks, p["path"], p["k"])
        seven_large(p, masks, groups)
        jobs.append(f'{p["k"]} {p["bonus"]} {p["path"]}')
    for i in range(0, len(jobs), 8):
        batch = jobs[i:i+8]
        lines = [str(len(batch)), *batch]
        lines.extend(f"{low} {n} {path}" for path, n, low in files(root))
        subprocess.run([root / "stream", w / "masks"], input="\n".join(lines)+"\n",
                       text=True, check=True)


def prove(tree, prices, masks, rows, bounds, used):
    if isinstance(tree, str):
        p = prices[tree]
        assert p["k"] == len(rows) and p["bonus"] == 0
        used.add(tree)
        gap = residual(p["path"], masks, rows, 20)
        for b, t, x in p["adjust"]:
            assert type(x) is int
            direction, limit = bounds[b, t]
            assert direction * x >= 0
            gap += x * limit
        assert gap < 0, (tree, gap)
        return gap
    b, t, q, left, right = tree
    assert all(type(v) is int for v in (b, t, q))
    if b == -1:
        assert 0 <= t < len(masks)
    else:
        assert b in [0, *bits(L)] and t >= 0 and not t & ~716
    assert (b, t) not in bounds
    a = prove(left, prices, masks, rows, {**bounds, (b, t): (1, q)}, used)
    c = prove(right, prices, masks, rows, {**bounds, (b, t): (-1, q+1)}, used)
    return max(a, c)


def ledger(w, prices):
    masks = list(map(int, (w / "masks").read_text().split()))
    common = [set(map(int, line.split())) for line in (w / str(L)).read_text().splitlines()[:-1]]
    assert len(common) == 20
    assert {i for i, r in enumerate(common) if 67 in r} == {8, 19}
    assert common[8] == {57, 67, 154, 291}
    assert common[19] == {67, 235, 265, 291}
    assert common[17] == {3, 30, 211, 225, 277}
    triples = {(8, 15, 17), (14, 17, 19), (15, 17, 19)}
    exceptions = {(a, b, 9, c) if b == 8 else (a, 9, c, b)
                  for a, c in [(6, 15), (7, 14)] for b in (8, 19)}
    assert common[6] | common[15] == common[7] | common[14]
    trees = {tuple(pack): tree for pack, tree in json.loads(Path("trees.json").read_text())}
    used = set()
    yield ["K", "pack", "F_min", "F_max", "exclusion", "margin"]
    counts = Counter()
    with (previous / "packs.csv").open() as source:
        for record in csv.DictReader(source):
            if record["low"] != "20" or record["exclusion"]:
                continue
            pack = tuple(map(int, record["common"].split()))
            k = len(pack)
            rows = [common[i] for i in pack]
            lo, hi = int(record["F_min"]), int(record["F_max"])
            margin = 0
            reason = ""
            for tag, p in prices.items():
                if p["adjust"] or (p["k"] == 3 and k != 3):
                    continue
                gap = residual(p["path"], masks, rows, 20)
                if p["bonus"] > 0:
                    lo = max(lo, -(gap // scale))
                elif p["bonus"] < 0:
                    hi = min(hi, gap // scale)
                elif gap < margin:
                    reason, margin = tag, gap
            if not reason:
                assert len({8, 19}.intersection(pack)) == 1
            if pack in trees:
                margin = prove(trees.pop(pack), prices, masks, rows, {}, used)
                reason = "split"
            if not reason and lo > hi:
                reason = "full"
            if not reason:
                assert 17 in pack or pack in exceptions
                assert k != 3 or pack in triples
            counts[k, "excluded" if reason else "left"] += 1
            yield [k, record["common"], lo, hi, reason, margin]
    assert not trees
    assert {tag for tag, p in prices.items() if p["adjust"]} <= used
    assert [counts[k, "left"] for k in (3, 4, 5)] == [3, 31, 24]
    print(counts, flush=True)


def test_forced(root):
    w = root / "parent"
    with tempfile.TemporaryDirectory() as tmp:
        masks = list(map(int, (w / "masks").read_text().split()))
        prices = read_prices(Path(tmp), masks)
        verify(root, masks, prices)
        with Path("ledger.csv").open() as f:
            assert list(csv.reader(f)) == [list(map(str, r)) for r in ledger(w, prices)]


if __name__ == "__main__":
    if not __debug__:
        raise RuntimeError("checks need assertions")
    test_forced(Path(sys.argv[1]))
