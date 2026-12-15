"""Check boundary rounding and reject altered price and pack evidence."""
from pathlib import Path
import sys
import tempfile

import test_counts as audit


def reject(fn):
    try:
        fn()
    except AssertionError:
        return
    raise AssertionError("invalid evidence accepted")


def controls(root):
    masks = list(map(int, (root / "parent/masks").read_text().split()))
    with tempfile.TemporaryDirectory() as tmp:
        tables = audit.read_prices(Path(tmp), masks)
        chosen = [tuple(map(int, r.split())) for r in
                  (root / "parent/7475").read_text().splitlines()[:-1]]
        rows = [chosen[i] for i in (1, 8, 15, 17)]
        lo, hi = audit.interval(masks, rows, tables)
        assert lo == (9, "min15", -8244691)
        assert hi == (9, "max15", 9985297)
        for name in ("min15", "max15"):
            broken = dict(tables)
            broken[name] = dict(tables[name], bonus=0)
            reject(lambda: audit.interval(masks, rows, broken))
        reject(lambda: audit.interval(masks, rows + [rows[0]], tables))
        # Reverse every signed adjustment.
        flipped = {name: dict(r, bonus=-r["bonus"]) for name, r in tables.items()}
        reject(lambda: audit.classify(root, masks, flipped))
        _, ledger, left = audit.classify(root, masks, tables)
        assert "1 8 14 17" not in left.splitlines()
        assert "1 8 14 17,12,9," in ledger
        assert "1 8 15 17" in left.splitlines()
        assert audit.scale == 10**6
        for r, lower, upper in [(-1000001, 2, -2), (-1000000, 1, -1), (999999, 0, 0)]:
            assert -(r // audit.scale) == lower and r // audit.scale == upper
    print("four negative controls and three rounding cases passed")


if __name__ == "__main__":
    if not __debug__:
        raise RuntimeError("checks need assertions")
    controls(Path(sys.argv[1]))
