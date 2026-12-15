"""Check failures at the tree, price and projection boundaries."""
import os
from pathlib import Path
import subprocess
import sys
import tempfile

import test_high as audit


def expect_abort(command, marker, **kwargs):
    run = subprocess.run(command, capture_output=True, text=True, **kwargs)
    assert run.returncode < 0 and marker in run.stderr, run.stderr


def controls(root):
    source = Path.cwd()
    audit.parent = audit.parent.resolve()
    masks = list(map(int, (root / "parent/masks").read_text().split()))
    with tempfile.TemporaryDirectory() as td:
        tmp = Path(td)
        os.chdir(tmp)

        def check():
            return audit.classify(root, audit.read_prices(tmp, masks))

        def reset():
            for name in ("trees.json", "remaining.txt", "charges.txt"):
                Path(name).write_bytes((source / name).read_bytes())

        reset()
        occupied = check()
        for name, old, new in [
            ("trees.json", "1024,", "1023,"),
            ("trees.json", "stronger5-19.000", "stronger5-19.01"),
            ("charges.txt", "1306701", "-1306701"),
            ("charges.txt", "-11933391", "0"),
            ("remaining.txt", "0 8 14 17\n", ""),
        ]:
            reset()
            path = Path(name)
            text = path.read_text()
            assert old in text
            path.write_text(text.replace(old, new, 1))
            try:
                check()
            except (AssertionError, KeyError):
                continue
            raise AssertionError((name, old, new))

        # Zero membership prices and a positive unit fail on the first base.
        table = tmp / "zero"
        table.write_text("unit 0 10000000\nfee 0 0\n")
        with (root / "parent/nine").open() as f:
            expect_abort([root / "seven-low", root, table], "c >= 0", stdin=f)

        # A negative fee with no other charges must reach a feasible full cover.
        zeros = [0] * (13 + sum(m.bit_count() for m in masks))
        data = [len(occupied), 1, *sorted(occupied), -1, *zeros]
        expect_abort([root / "seven-high", root / "parent/ten"], "left",
                     input=" ".join(map(str, data)))
        os.chdir(source)
    print("seven negative controls passed")


if __name__ == "__main__":
    if not __debug__:
        raise RuntimeError("checks need assertions")
    controls(Path(sys.argv[1]).resolve())
