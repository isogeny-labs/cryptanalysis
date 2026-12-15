"""Check corrupted endpoint and full selection certificates."""
from copy import deepcopy
import json
from pathlib import Path
import sys
import tempfile
from unittest import TestCase

from test_limit import endpoints, load, read_prices, signed_bounds

if not __debug__:
    raise RuntimeError("checks need assertions")
masks, common, packs, _ = load(Path(sys.argv[1]))
reject = TestCase().assertRaises
trees = json.loads(Path("trees.json").read_text())
x = json.loads(Path("adjustments.json").read_text())
with tempfile.TemporaryDirectory() as tmp:
    tables = read_prices(Path(tmp), masks)
    zero = {k: t for k, t in tables.items() if not t["bonus"]}
    signed = {k: t for k, t in tables.items() if t["bonus"]}
    gaps = endpoints(trees, zero, masks, common, packs)
    survivors = set(packs) - gaps.keys()
    signed_bounds(signed, x, masks, common, survivors)
    with reject(AssertionError):
        endpoints(trees[:-1], zero, masks, common, packs)
    bad = deepcopy(trees)
    bad[0][3][2] = 0.5
    with reject(AssertionError):
        endpoints(bad, zero, masks, common, packs)
    with reject(AssertionError):
        signed_bounds(signed, {k: -v for k, v in x.items()}, masks, common, survivors)
    with reject(AssertionError):
        signed_bounds(signed, {k: -1 for k in x}, masks, common, survivors)
print("four negative controls passed")
