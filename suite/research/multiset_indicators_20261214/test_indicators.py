"""Reconstruct the certificates and check the prior grid comparison."""
import csv
from itertools import combinations_with_replacement as pairs
from math import comb
from pathlib import Path
import subprocess
import sys
import unittest

from sites import grids

PAIRS = list(pairs(range(3), 2))


def determinant(a):
    if not a:
        return 1
    return sum((-1)**j*x*determinant([r[:j]+r[j+1:] for r in a[1:]])
               for j,x in enumerate(a[0]) if x) % 13


def independent(t):
    def poly(x,y):
        return [(x-y)**2, -2*(x+y)*(x*y+1)-4, (x*y-1)**2-4*(x+y)]
    for a,b,c in pairs(range(13),3):
        p,q = poly(a,b),poly(c,t)
        if determinant([p+[0],[0]+p,q+[0],[0]+q]) == 0:
            yield ((a+b+c)%13,(a*b+a*c+b*c)%13,a*b*c%13)


def dot(x,y):
    return sum(a*b for a,b in zip(x,y,strict=True)) % 13


def wt(x):
    return sum(a != 0 for a in x)


def verify(rows,f,base,proof,direct):
    n = len(rows)
    other = [i for i in range(n) if i not in f]
    assert sorted(set(f)) == f and len(other) == n-4
    frame = [rows[i][:4] for i in f]
    inv = pow(determinant(frame), -1, 13)
    # Cramer's rule, then a separate check on the graph.
    ev = [r[:4]+[int(i==j) for j in other] for i,r in enumerate(rows)]
    def expand(v):
        val = [dot(v,r[4:]) for r in rows]
        a = [inv*determinant([x[:j]+[val[i]]+x[j+1:]
                             for i,x in zip(f,frame)])%13 for j in range(4)]
        y = a+[(val[i]-dot(rows[i][:4],a))%13 for i in other]
        assert [dot(r,y) for r in ev] == val
        return v+y

    short = 0
    for i,j in pairs(range(1,n),2):
        if j<4:
            continue
        c = ev[other[j-4]][i]
        assert all(r[i]*r[j]%13 == c*r[j] for r in ev)
        short += 1+int(c!=0)
    assert base == short
    assert direct == base+sum(wt(expand([int(i==j) for i in range(6)])) for j in range(6))
    vectors = [proof[j+1:j+7] for j in range(0,42,7)]
    assert determinant(vectors) and all(0<=x<13 for v in vectors for x in v)
    result = []
    for w,v in zip(proof[::7],vectors,strict=True):
        row = expand(v)
        assert w == wt(row)
        result.extend([w,*row])
    return result,base+sum(proof[::7])


class IndicatorTests(unittest.TestCase):
    def test_indicators(self):
        with Path('../multiset_rewrites_20261214/costs.csv').open() as stream:
            refs = list(csv.DictReader(stream))
        src = iter(Path('proof.txt').read_text().splitlines())
        data = []
        report = []
        for t,pts in enumerate(grids()):
            self.assertEqual(pts,list(independent(t)))
            tag,index,n,count,direct,ties = next(src).split()
            assert tag=='G' and int(index)==t and int(n)==len(pts)==len(set(pts))
            n,count,direct,ties = map(int,(n,count,direct,ties))
            m = n*(n-1)//2
            rows = [[1,*p]+[p[i]*p[j]%13 for i,j in PAIRS] for p in pts]
            assert all(any(r[j] for r in rows) for j in range(4,10))
            lower = m+6+n-4+sum(max(0,n-4-sum(p[j]==0 for p in pts)) for j in range(3))
            data.extend([n,count,direct,ties])
            for r in rows:
                data.extend(r)
            totals = []
            for _ in range(ties):
                tag,*parts = next(src).split()
                assert tag=='F' and len(parts)==47
                *f,base = map(int,parts[:5])
                flag,total = verify(rows,f,base,list(map(int,parts[5:])),direct)
                data.extend(f+flag)
                assert lower<=total<=direct
                totals.append(total)
            match = [r for r in refs if int(r['t'])==t]
            assert len(match)==5 and all(int(r['n'])==n and int(r['m'])==m for r in match)
            report.append([t,n,m,comb(n,4),count,ties,lower,min(totals),direct,
                           min(int(r['tree']) for r in match),min(int(r['two']) for r in match)])
        assert next(src,None) is None
        if DEST:
            subprocess.run([DEST/'check'],input=' '.join(map(str,data)),text=True,check=True)
            with (DEST/'costs.csv').open('w') as out:
                writer = csv.writer(out,lineterminator='\n')
                writer.writerow('t n m subsets frames ties lower unrestricted direct tree two'.split())
                writer.writerows(report)
            print('Totals',*[sum(col) for col in zip(*report)])


DEST = None
if __name__=='__main__':
    if len(sys.argv)>1 and not sys.argv[1].startswith('-'):
        DEST = Path(sys.argv.pop(1))
    unittest.main()
