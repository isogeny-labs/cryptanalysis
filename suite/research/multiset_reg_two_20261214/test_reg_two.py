"""Reconstruct every product by interpolation on direct determinant fibers."""
import csv
import hashlib
from itertools import combinations_with_replacement as words
import json
from math import comb
from pathlib import Path
import sys
from tempfile import TemporaryDirectory
import unittest

sys.path.insert(0,str(Path('../multiset_cubic_width_20261214').resolve()))
from test_cubic_width import basis, evaluate, exact_rank, sylvester


def inverse(columns):
    n = len(columns)
    rows = [list(v)+[int(i==j) for j in range(n)] for i,v in enumerate(zip(*columns))]
    for i in range(n):
        j = next(k for k in range(i,n) if rows[k][i])
        rows[i],rows[j] = rows[j],rows[i]
        a = pow(rows[i][i],-1,13)
        rows[i] = [x*a%13 for x in rows[i]]
        for j in range(n):
            if i!=j and (a:=rows[j][i]):
                rows[j] = [(x-a*y)%13 for x,y in zip(rows[j],rows[i])]
    return [r[n:] for r in rows]


def audit(dest):
    flag = json.loads((dest/'flag.json').read_text())
    assert flag[:4]==[[0]*i+[1] for i in range(4)]
    original, = [x['forms'] for x in json.loads(
        Path('../multiset_grid_degree_20261214/witnesses.json').read_text()) if x['width']==7]
    assert flag[9:13]==[[0]*4+f for f in original]
    sites = list(words(range(13),3))
    cols = [bytes(x) for x in zip(*[((a+b+c)%13,(a*b+a*c+b*c)%13,a*b*c%13)
                                    for a,b,c in sites])]
    assert len(set(zip(*cols)))==455
    mons = basis(3,6)
    pool = [evaluate(u,cols) for u in mons]
    assert all(f[-1] and len(f)<=len(mons) and min(f)>=0 and max(f)<13 for f in flag)
    degrees = [len(mons[len(f)-1]) for f in flag]
    values = [bytes(sum(x*y for x,y in zip(f,p))%13 for p in zip(*pool)) for f in flag]
    with Path('../multiset_quad_only_20261214/audit.csv').open() as f:
        old = {int(row['t']):row for row in csv.DictReader(f)}
    ranks = []
    tables = bytearray()
    with (dest/'audit.csv').open('w') as f:
        out = csv.writer(f,lineterminator='\n')
        out.writerow('t n w h0 h1 h2 h3 h4 h5 h6 rows terms old_w old_rows old_terms'.split())
        for t in range(13):
            indices = [i for i,s in enumerate(sites) if not sylvester(s,t)]
            n = len(indices)
            assert n==int(old[t]['n'])
            elementary = [bytes(v[i] for i in indices) for v in pool]
            h = [exact_rank(elementary[:comb(d+3,3)]) for d in range(7)]
            assert h[5]<n==h[6]
            ranks.append(h)
            active = [bytes(v[i] for i in indices) for v in values[:n]]
            assert exact_rank(active)==n
            inv = inverse(active)
            support = 0
            pairs = list(words(range(1,n),2))
            assert len(pairs)==comb(n,2)
            for i,j in pairs:
                product = [x*y%13 for x,y in zip(active[i],active[j])]
                coeffs = bytes(sum(a*b for a,b in zip(r,product))%13 for r in inv)
                assert all(sum(a*b for a,b in zip(coeffs,p))%13==z
                           for p,z in zip(zip(*active),product))
                tables.extend(coeffs)
                support += 1+n-coeffs.count(0)
            out.writerow([t,n,n-1,*h,len(pairs),support,old[t]['w'],old[t]['rows'],old[t]['support']])
    assert len(flag)==max(h[-1] for h in ranks)
    with (dest/'profile.csv').open('w') as f:
        out = csv.writer(f,lineterminator='\n')
        out.writerow('slot degree low0 low1 low2 low3 low4 low5 low6'.split())
        for j,d in enumerate(degrees,1):
            counts = [sum(x<=k for x in degrees[:j]) for k in range(7)]
            for k,count in enumerate(counts):
                # All prefixes, including constraints from fibers that have ended.
                assert count==min([j]+[h[k]+max(0,j-h[-1]) for h in ranks])
            out.writerow([j,d,*counts])
    assert hashlib.sha256(tables).hexdigest()==Path('tables.sha256').read_text().split()[0]
    if (dest/'tables.bin').exists():
        assert tables==(dest/'tables.bin').read_bytes()
    print('verified every product and all 399 degree bounds')


class TableTests(unittest.TestCase):
    def test_reg_two(self):
        with TemporaryDirectory() as tmp:
            dest = Path(tmp)
            (dest/'flag.json').write_bytes(Path('flag.json').read_bytes())
            audit(dest)
            for name in ('audit.csv','profile.csv'):
                self.assertEqual((dest/name).read_bytes(),Path(name).read_bytes())


if __name__=='__main__':
    if len(sys.argv)==2 and Path(sys.argv[1]).is_dir():
        audit(Path(sys.argv[1]))
    else:
        unittest.main()
