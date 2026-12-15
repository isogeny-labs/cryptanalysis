"""Audit the integer certificate on fresh determinant fibers."""
import csv
from io import StringIO
from itertools import combinations_with_replacement as words
from pathlib import Path
import subprocess
import sys
import unittest

sys.path.insert(0,str(Path('../multiset_seven_cuts_20261214').resolve()))
sys.path.insert(0,str(Path('../multiset_indicator_flag_20261214').resolve()))
from test_seven_cuts import sylvester,evaluate
from off_lines import obstruction


def audit(exe):
    sites = list(words(range(13),3))
    points = [((x+y+z)%13,(x*y+x*z+y*z)%13,x*y*z%13) for x,y,z in sites]
    assert len(set(points))==455
    fibers = [{p for s,p in zip(sites,points) if not sylvester(s,t)} for t in range(13)]
    union = sorted(set.union(*fibers))
    assert len(union)==295
    large = (0,1,4,5,8,10,11,12)
    small = (2,3,6,9)
    assert sum(58-len(fibers[t]) for t in large)==18
    assert sum(len(fibers[t])-1 for t in small)==102 and len(fibers[7])==42
    for triple in [(1,5,12),(4,8,11)]:
        assert sum(sum(p in fibers[t] for t in triple)>=2 for p in union)==58
    # Full-scope degree-eleven indicators are excluded by the earlier
    # independent line and annihilator test. Needed only for the refinement.
    pool = [evaluate(u,list(zip(*points))) for d in range(12) for u in words(range(3),d)]
    obstruction(fibers,points,pool)
    costs = {}
    with Path('prices.csv').open() as f:
        for row in csv.DictReader(f):
            u,v,r,t,price = map(int,row.values())
            p = u,v,r
            assert 0<=t<13 and p in fibers[t] and price>0 and (p,t) not in costs
            costs[p,t] = price
    assert len(costs)==41 and sum(costs.values())==267
    data = []
    for p in union:
        mask = sum(1<<t for t,f in enumerate(fibers) if p in f)
        data.extend([*p,mask,*(costs.get((p,t),0) for t in range(13))])
    text = subprocess.check_output([exe],input=' '.join(map(str,data)),text=True)
    results = {int(row['mask']):row for row in csv.DictReader(StringIO(text))}
    positive = {}
    for s in range(8192):
        has = lambda t:(s>>t)&1
        score = sum(has(t) for t in small)+2*has(7)-2-2*sum(1-has(t) for t in large)
        if score>0:
            positive[s] = score
    assert len(positive)==60 and results.keys()==positive.keys()
    for s,row in results.items():
        assert int(row['surplus'])==positive[s]
        assert not int(row['matches']) or int(row['min_price'])>=10*positive[s]
    print('verified',len(results),'scopes and',sum(int(r['matches']) for r in results.values()),'matched covers')
    return text


EXE = None


class DegreeTests(unittest.TestCase):
    def test_ten(self):
        if not EXE:
            self.skipTest('run ./replay.sh to compile the verifier')
        self.assertEqual(audit(EXE),Path('audit.csv').read_text())


if __name__=='__main__':
    if len(sys.argv)>1 and Path(sys.argv[1]).is_file():
        EXE = sys.argv.pop(1)
    unittest.main()
