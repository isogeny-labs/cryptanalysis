"""Reject missing coverage, malformed events, a wrong scale and a reversed bound."""
from copy import deepcopy
import json
from pathlib import Path
import sys
import tempfile
from unittest import TestCase

from test_joint import classify, full_price, load, read_prices

if not __debug__:
    raise RuntimeError("checks need assertions")
reject = TestCase().assertRaises
data = load(Path(sys.argv[1]))[:3]
trees = json.loads(Path("trees.json").read_text())
with tempfile.TemporaryDirectory() as tmp:
    tables = read_prices(Path(tmp), data[0])
    with reject(AssertionError):
        classify(trees[:-1], tables, *data)
    bad = deepcopy(trees)
    bad[0][2][1] = 1
    with reject(AssertionError):
        classify(bad, tables, *data)
    changed = deepcopy(tables)
    tag = next(k for k in tables if k.startswith("F"))
    changed[tag]["adjust"][1][2] += 1
    with reject(AssertionError):
        classify(trees, changed, *data)
    for sign in (1, -1):
        changed = deepcopy(tables)
        tag = next(k for k, t in tables.items()
                   if not k.startswith("F") and sign * full_price(t) > 0)
        for term in changed[tag]["adjust"]:
            if term[0] == -2:
                term[2] *= -1
        with reject(AssertionError):
            classify(trees, changed, *data)
print("five negative controls passed")
