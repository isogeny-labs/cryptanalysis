"""Check the affine completion against direct symmetric evaluations."""
import csv
from itertools import combinations_with_replacement as words
import json
from math import comb
from pathlib import Path
import subprocess
import sys
import unittest

parent = Path('../multiset_ambient_20261214')
sys.path.insert(0,str(parent.resolve()))
from test_ambient import sylvester, read


previous = Path('../multiset_quadratic_grid_20261214')


def audit(d):
    forms = json.loads((previous/'forms.json').read_text())
    blob = bytearray(x for f in forms for x in f)
    frame = list(map(int,(d/'frame.txt').read_text().split()))
    trace = read(d/'search.csv')
    best = min(trace,key=lambda r:int(r['cost']))
    assert frame==list(map(int,best['frame'].split()))
    assert (int(best['cost']),int(best['delta']))==(293715,0)
    for i in frame:
        blob.extend(i.to_bytes(2,'big'))
    for name,size in [('rules',435*455+425*29),('definitions',425*455),('map',35*455)]:
        data = (d/(name+'.bin')).read_bytes()
        assert len(data)==size
        print(name,size-data.count(0),size)
        blob.extend(data)
    q = json.loads((d/'constraints.json').read_text())
    costs = read(d/'costs.csv')
    for t,(row,c) in enumerate(zip(q,costs,strict=True)):
        assert len(row)==455 and int(c['t'])==t
        assert int(c['terms'])==sum(bool(x) for x in row) and int(c['degree'])==1
        assert int(c['translate'])==455*int(c['orbits'])
        blob.extend(row)
    for t in range(13):
        blob.extend(sylvester(p,t) for p in words(range(13),3))
    with (d/'summary.csv').open('wb') as f:
        subprocess.run([d/'verify'],input=blob,stdout=f,check=True)
    for r,s,c in zip(read(d/'summary.csv'),read(previous/'summary.csv'),costs,strict=True):
        assert (r['t'],r['n'],r['terms'])==(s['t'],s['n'],c['terms'])


class AffineGridTests(unittest.TestCase):
    def test_bounds(self):
        self.assertEqual(comb(15,3),455)
        self.assertLess(comb(14,3),455)
        self.assertEqual(comb(455,2),103285)
        if DEST:
            audit(DEST)


DEST = None
if __name__=='__main__':
    if len(sys.argv)>1 and not sys.argv[1].startswith('-'):
        DEST = Path(sys.argv.pop(1))
    unittest.main()
