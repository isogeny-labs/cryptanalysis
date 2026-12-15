"""Check the adapted algebra against every original determinant fiber."""
import csv
from itertools import combinations_with_replacement as pairs
import json
from math import comb
from pathlib import Path
import subprocess
import sys
import unittest

parent = Path('../multiset_reg_two_20261214')
sys.path.insert(0,str(parent.resolve()))
from test_reg_two import basis, evaluate, exact_rank, sylvester


def push(matrix,values):
    n = len(values)
    assert len(matrix)==n and all(len(r)==n and min(r)>=0 and max(r)<13 for r in matrix)
    return [bytes(sum(x*y for x,y in zip(r,col))%13 for col in zip(*values)) for r in matrix]


def verify(system,points,old,frame):
    n = len(points)
    values = push(system['forward'],old)
    assert push(system['backward'],values)==old
    assert exact_rank(values)==n
    assert values[:len(frame)]==old[:len(frame)]
    assert values[len(frame):]==[bytes(int(i==j) for j in range(n))
                                for i in range(n) if i not in frame]
    support = 0
    for (i,j),row in zip(pairs(range(1,n),2),system['rhs'],strict=True):
        assert [k for k,c in row]==sorted(set(k for k,c in row))
        assert all(0<=k<n and 0<c<13 for k,c in row)
        for m in range(n):
            assert (values[i][m]*values[j][m]-sum(c*values[k][m] for k,c in row))%13==0
        support += 1+len(row)
    return [support]+[sum(sum(x!=0 for x in r) for r in system[key])
                      for key in ('forward','backward')]


def audit(dest,checker):
    flag = json.loads((parent/'flag.json').read_text())
    systems = json.loads((dest/'changes.json').read_text())
    assert len(systems)==13
    with (parent/'audit.csv').open() as f:
        previous = list(csv.DictReader(f))
    sites = list(pairs(range(13),3))
    cases = [sorted(((a+b+c)%13,(a*b+a*c+b*c)%13,a*b*c%13)
                    for a,b,c in sites if not sylvester((a,b,c),t)) for t in range(13)]
    data = ' '.join(str(a) for points in cases for a in [len(points)]+[x for p in points for x in p])
    checks = subprocess.check_output([checker],input=data,text=True).splitlines()
    assert len(checks)==13
    with (dest/'sparse.csv').open('w') as f:
        out = csv.writer(f,lineterminator='\n')
        out.writerow('t n rows actions subsets frames ties pure map inverse mixed kept_map kept_inverse dense cubic'.split())
        for t,points in enumerate(cases):
            system = systems[t]
            n = len(points)
            assert n==len(set(points))==int(previous[t]['n'])
            pool = [evaluate(u,list(zip(*points)))[:n] if u else bytes([1])*n for u in basis(3,6)]
            old = [bytes(sum(x*y for x,y in zip(r,col))%13 for col in zip(*pool)) for r in flag[:n]]
            assert exact_rank(old)==n
            record = system['search']
            frame = record['frame']
            assert record['total']==comb(n,4)
            assert list(map(int,checks[t].split()))==[record['valid'],record['ties'],record['best'],*frame]
            pure = verify(system['pure'],points,old,[0])
            mixed = verify(system['mixed'],points,old,frame)
            assert pure[0]==comb(n,2)+n-1 and mixed[0]==record['best']
            assert system['steps']==12*sum(len(set(p[:k] for p in points)) for k in range(3))
            out.writerow([t,n,comb(n,2),system['steps'],record['total'],record['valid'],
                          record['ties'],*pure,*mixed,previous[t]['terms'],previous[t]['old_terms']])


DEST = CHECKER = None


class SparseTests(unittest.TestCase):
    def test_sparse_two(self):
        with Path('sparse.csv').open() as f:
            records = list(csv.DictReader(f))
        self.assertEqual(len(records),13)
        for r in records:
            n = int(r['n'])
            self.assertEqual(int(r['pure']),comb(n,2)+n-1)
            self.assertEqual(int(r['subsets']),comb(n,4))
        for key in ('pure','mixed'):
            self.assertLess(20*sum(int(r[key]) for r in records),sum(int(r['dense']) for r in records))

    def test_sparse_two_full(self):
        if DEST is None:
            self.skipTest('use replay.sh to generate the tables and compile the independent verifier')
        audit(DEST,CHECKER)
        self.assertEqual((DEST/'sparse.csv').read_bytes(),Path('sparse.csv').read_bytes())


if __name__=='__main__':
    if len(sys.argv)==3 and Path(sys.argv[1]).is_dir():
        DEST,CHECKER = Path(sys.argv.pop(1)),sys.argv.pop(1)
    unittest.main()
