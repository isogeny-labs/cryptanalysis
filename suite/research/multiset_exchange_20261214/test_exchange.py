"""Check both maps on determinant fibers and compare all fixed heights."""
import csv
from collections import Counter
import json
from pathlib import Path
import sys
import unittest
sys.path.insert(0,str(Path('../multiset_packing_20261214').resolve()))
from test_packing import audit

def support(v):
    return sum(x!=0 for x in v)

DEST=EXE=None

class ExchangeTests(unittest.TestCase):
    def test_exchange(self):
        if DEST is None:
            self.skipTest('use ./replay.sh to regenerate maps and build the checker')
        before=json.loads((DEST/'before.json').read_text())
        after=json.loads((DEST/'scaled.json').read_text())
        self.assertEqual(before['fibers'],after['fibers'])
        self.assertEqual(sum(map(support,before['forms'])),11910)
        self.assertEqual(sum(map(support,after['forms'])),9685)
        for a,b in zip(before['forms'],after['forms'],strict=True):
            self.assertLessEqual(support(b),support(a))
        raw=DEST/'baseline'
        raw.mkdir()
        (raw/'scaled.json').write_bytes((DEST/'before.json').read_bytes())
        audit(raw,EXE)
        audit(DEST,EXE)
        self.assertEqual((raw/'audit.csv').read_bytes(),(DEST/'audit.csv').read_bytes())
        with (DEST/'degrees.csv').open() as f:
            rows=list(csv.DictReader(f))
        self.assertEqual(Counter(int(r['degree']) for r in rows),{9:17,10:40})
        with (DEST/'audit.csv').open() as f:
            audit_rows=list(csv.DictReader(f))
        self.assertEqual(sum(int(r['terms']) for r in audit_rows),15005)
        self.assertEqual(sum(int(r['decoder']) for r in audit_rows),1608)
        for name in ['audit.csv','degrees.csv']:
            self.assertEqual((DEST/name).read_bytes(),Path(name).read_bytes())

if __name__=='__main__':
    if len(sys.argv)==3:
        DEST,EXE=map(Path,sys.argv[1:])
        del sys.argv[1:]
    unittest.main()
