"""Negative controls for row coverage, omission masks and signed budgets."""
from pathlib import Path
import sys
import tempfile

from omissions import allowed, check, witness
from test_omissions import parent, quotas, read_prices


def reject(fn):
    try:
        fn()
    except AssertionError:
        return
    raise AssertionError("corrupted input accepted")


def controls(root):
    raw = list(map(int, (root / "parent/masks").read_text().split()))
    masks = [sum(i for i, b in [(1, 1), (2, 5), (4, 12)] if m >> b & 1) for m in raw]
    assert not allowed({1: 3, 2: 6, 4: 5})  # directed cycle
    assert not allowed({1: 7, 2: 7, 4: 5})  # two lost triple memberships
    omit = dict.fromkeys((1, 2, 4), masks.index(7))
    rows = witness(masks, omit, 2)
    check(masks, omit, rows)
    reject(lambda: check(masks, omit, rows[:-1]))
    reject(lambda: check(masks, omit, [rows[1], *rows[1:]]))
    reject(lambda: check(masks, {**omit, 1: masks.index(1)}, rows))

    common = [set(map(int, line.split())) for line in
              (root / "parent/7475").read_text().splitlines()[:-1]]
    packs = [tuple(map(int, line.split())) for line in
             (parent / "remaining.txt").read_text().splitlines()]
    with tempfile.TemporaryDirectory() as tmp:
        tables = read_prices(Path(tmp), raw)
        def test():
            quotas(raw, common, packs, tables)

        reject(lambda: quotas(raw, common, packs, {}))
        event = tables["fiber7"]["adjust"][0]
        event[2] *= -1
        reject(test)
        event[2] = -1
        reject(test)
        event[1] = 8
        reject(test)
    print("nine negative controls passed")


if __name__ == "__main__":
    if not __debug__:
        raise RuntimeError("checks need assertions")
    controls(Path(sys.argv[1]))
