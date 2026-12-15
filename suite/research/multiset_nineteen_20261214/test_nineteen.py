"""Integer checks for prescribed subsets of common low rows."""
from itertools import combinations
from pathlib import Path
import subprocess
import sys
import csv

parent = Path("../multiset_twenty_20261214")
sys.path.insert(0, str(parent.resolve()))
from verify import L, bits, check, high_files, scale


def schedules(m, root):
    # The parent streams all explicit rows in batches of at most eight prices.
    w = root / "parent"
    files = high_files(w) + [(root / name, n, 0) for name, n in [
        ("h4-8", 2763600), ("h4-64", 2802332), ("h512-8", 2799725), ("h512-64", 2771250)]]
    files.extend((w / f"pair{i}", n, 1) for i, n in enumerate([116166, 2011153, 114368, 3887787]))
    files.extend((w / f"base{i}", n, 1) for i, n in enumerate([
        1857651, 210646, 1455312, 1558504, 627224, 655229, 806425, 685015]))
    for i in range(8):
        for a in (4, 512):
            for b in (8, 64):
                n = 0 if i in (3, 7) else 4 + 2 * int((i, a, b) == (1, 512, 8))
                files.append((root / f"l{i}-{a}-{b}", n, 1))
    jobs = [(2, scale, Path("min1.txt")), (2, -scale, Path("max1.txt"))]
    jobs += [(int(path.name[3]), 0, path) for path in sorted(Path(".").glob("cut*.txt"))]
    for k, bonus, path in jobs:
        assert k in (2, 3, 4, 5)
        check(m, path, k)
    for i in range(0, len(jobs), 8):
        batch = jobs[i:i+8]
        lines = [str(len(batch))] + [f"{k} {bonus} {path}" for k, bonus, path in batch]
        lines += [f"{low} {n} {path}" for path, n, low in files]
        subprocess.run([root / "stream", w / "masks"], input="\n".join(lines)+"\n",
                       text=True, check=True)


def residual(path, m, rows, low):
    # Remove the prescribed rows completely, including their misses and fees.
    prices = {}
    for line in path.read_text().splitlines():
        a, b, c = line.split()
        prices[a, int(b)] = int(c)
    def get(a, b=0):
        return prices.get((str(a), b), 0)
    unit = prices.get(("unit", 0), scale)
    total = (57-len(rows))*get("fee") - (low-len(rows))*unit
    for b in bits(8191):
        sites = {i for i, r in enumerate(m) if r & b}
        misses = 58-len(sites)
        for row in rows:
            if b & L:
                site, = (i for i in row if m[i] & b)
                sites.remove(site)
            else:
                misses -= 1
        assert misses >= 0
        total += misses*get("miss", b) + sum(get(i, b) for i in sites)
    return total


def classify(w):
    m = list(map(int, (w / "masks").read_text().split()))
    common = [tuple(map(int, line.split())) for line in (w / str(L)).read_text().splitlines()[:-1]]
    assert len(m) == 295 and len(common) == len(set(common)) == 20
    assert {tuple(sorted(r)) for r in common} == {
        tuple(sorted(v)) for s, *v in (map(int, line.split()) for line in (w / "low.txt").open())
        if s & L == L}
    sys.path.insert(0, str(Path("../multiset_packing_20261214").resolve()))
    from test_packing import domains
    points, masks = domains()
    assert m == masks and (points[291], m[291]) == ((12, 11, 1), 34)
    assert (points[67], m[67]) == ((3, 1, 8), 2064)
    assert {i for i, row in enumerate(common) if 291 in row} == {8, 18, 19}
    assert set(common[17]) == {211, 277, 225, 30, 3}
    yield ["low", "K", "common", "F_min", "F_max", "exclusion"]
    for k in (1, 3, 4, 5):
        low = 19 if k == 1 else 20
        base = Path(".") if k == 1 else parent
        cuts = sorted(Path(".").glob("cut[45]-*.txt"))
        if k == 3:
            cuts += sorted(Path(".").glob("cut3-*.txt"))
        if k == 1:
            cuts = []
        n = kept = 0
        for pack in combinations(range(20), k):
            rows = [common[i] for i in pack]
            if len(set().union(*rows)) != sum(map(len, rows)):
                continue
            n += 1
            lo = -(residual(base / f"min{k}.txt", m, rows, low) // scale)
            hi = residual(base / f"max{k}.txt", m, rows, low) // scale
            reason = next((p.name for p in cuts if residual(p, m, rows, low) < 0), "")
            if lo > hi:
                reason = "empty interval"
            if not reason:
                kept += 1
                if k == 1:
                    assert 2 <= lo <= hi <= 14
                else:
                    assert len(set(pack) & {8, 18, 19}) == 1
                    if k in (3, 5):
                        assert 67 in set().union(*rows)
                    if k == 5:
                        assert 17 in pack
            yield [low, k, " ".join(map(str, pack)), lo, hi, reason]
        assert n == {1: 20, 3: 222, 4: 194, 5: 56}[k]
        assert kept == {1: 20, 3: 33, 4: 95, 5: 30}[k]
        print(k, n, kept, flush=True)


def test_nineteen(root):
    w = root / "parent"
    schedules(list(map(int, (w / "masks").read_text().split())), root)
    with Path("packs.csv").open() as f:
        assert list(csv.reader(f)) == [list(map(str, row)) for row in classify(w)]


if __name__ == "__main__":
    if not __debug__:
        raise RuntimeError("checks need assertions")
    test_nineteen(Path(sys.argv[1]))
