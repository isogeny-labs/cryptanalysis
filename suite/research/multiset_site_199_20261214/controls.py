"""Reject corrupted counter splits, adjustments, coverage and site labels."""
from copy import deepcopy
import json
from pathlib import Path
import sys
import tempfile
from unittest import TestCase

from test_site import consequences, exclude, inputs, read_prices

if not __debug__:
    raise RuntimeError("checks need assertions")
masks, common, packs = inputs(Path(sys.argv[1]))
tree = json.loads(Path("tree.json").read_text())
reject = TestCase().assertRaises
with tempfile.TemporaryDirectory() as tmp:
    tables = read_prices(Path(tmp), masks)
    remaining = exclude(tree, tables, masks, common, packs)
    consequences(common, remaining)
    bad = deepcopy(tree)
    bad[2] = 0.5
    with reject(AssertionError):
        exclude(bad, tables, masks, common, packs)
    bad = deepcopy(tree)
    bad[3][3][3][4] = bad[3][3][3][3]
    with reject(AssertionError):
        exclude(bad, tables, masks, common, packs)
    changed = deepcopy(tables)
    changed["four0000"]["adjust"][0][2] *= -1
    with reject(AssertionError):
        exclude(tree, changed, masks, common, packs)
    altered = deepcopy(common)
    altered[16].remove(199)
    with reject(AssertionError):
        consequences(altered, remaining)
print("four negative controls passed")
