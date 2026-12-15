"""Mutate the full count event, both signs and coverage."""
from copy import deepcopy
import json
from pathlib import Path
import sys
import tempfile
from unittest import TestCase

from test_misses import classify, full_price, load, read_prices

if not __debug__:
    raise RuntimeError("checks need assertions")
reject = TestCase().assertRaises
masks, common, packs, _ = load(Path(sys.argv[1]))
trees = json.loads(Path("trees.json").read_text())
with tempfile.TemporaryDirectory() as tmp:
    tables = read_prices(Path(tmp), masks)
    classify(trees, tables, masks, common, packs)
    with reject(AssertionError):
        classify(trees[:1], tables, masks, common, packs)
    bad = deepcopy(trees)
    split = bad[0][1][3]
    assert split[:2] == [-2, 0]
    split[1] = 1
    with reject(AssertionError):
        classify(bad, tables, masks, common, packs)
    for sign in (1, -1):
        changed = deepcopy(tables)
        tag = next(k for k, t in changed.items() if sign * full_price(t) > 0)
        for term in changed[tag]["adjust"]:
            if term[0] == -2:
                term[2] *= -1
        with reject(AssertionError):
            classify(trees, changed, masks, common, packs)
print("four negative controls passed")
