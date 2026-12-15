"""Verify the exported quadratic systems directly on sorted triples."""
import csv
from itertools import combinations_with_replacement as words
import json
from math import comb
from pathlib import Path
import sys
from tempfile import TemporaryDirectory
import unittest

parent = Path('../multiset_cubic_width_20261214')
sys.path.insert(0,str(parent.resolve()))
from test_cubic_width import basis, evaluate, multiples, polynomial, exact_rank, sylvester, draw


def audit(dest):
    data = json.loads((dest/'quadratics.json').read_text())
    forms = data['forms']
    stream = draw(4)
    assert forms==json.loads((parent/'equations.json').read_text())['forms']+[
        [next(stream) for _ in range(31)] for _ in range(2)]
    assert sorted(map(int,data['systems']))==list(range(13))
    with (parent/'audit.csv').open() as f:
        old = {int(row['t']):row for row in csv.DictReader(f)}
    sites = list(words(range(13),3))
    cols = [bytes(x) for x in zip(*[((a+b+c)%13,(a*b+a*c+b*c)%13,a*b*c%13)
                                    for a,b,c in sites])]
    assert len(set(zip(*cols)))==455
    pool = [evaluate(u,cols) for u in basis(3,4)[4:]]
    for form in forms:
        cols.append(bytes(sum(c*v for c,v in zip(form,values))%13 for values in zip(*pool)))
    terms = 0
    with (dest/'audit.csv').open('w') as f:
        out = csv.writer(f,lineterminator='\n')
        out.writerow('t n w relations rows support span top2 top3 old_width old_rows old_terms'.split())
        for t in range(13):
            indices = [i for i,s in enumerate(sites) if not sylvester(s,t)]
            n = len(indices)
            assert n==int(old[t]['n'])
            rows = data['systems'][str(t)]
            w = next(j for j in range(1,13) if comb(j+2,2)==len(rows[0]))
            assert w*(w+1)<3*n<=(w+1)*(w+2)
            need = comb(w+3,3)-n
            assert (len(rows)-1)*(w+1)<need<=len(rows)*(w+1)
            mons = basis(w,2)
            assert all(len(r)==len(mons) and min(r)>=0 and max(r)<13 and any(r[w+1:]) for r in rows)
            vals = [evaluate(u,cols) for u in mons]
            restricted = [bytes(v[i] for i in indices) for v in vals]
            assert exact_rank(restricted[:w+1])==w+1 and exact_rank(restricted)==n
            # Check even the off-fiber zero set on the ambient graph.
            zeros = [i for i,point in enumerate(zip(*vals))
                     if all(sum(a*b for a,b in zip(r,point))%13==0 for r in rows)]
            assert zeros==indices
            polys = [polynomial(mons,r) for r in rows]
            span = exact_rank(multiples(polys,w,3))
            top2,top3 = [exact_rank(multiples(polys,w,d,True)) for d in (2,3)]
            assert span==need and top2==len(rows)<comb(w+1,2) and top3==comb(w+2,3)
            support = sum(map(len,polys))
            terms += support
            out.writerow([t,n,w,len(mons)-n,len(rows),support,span,top2,top3,
                          old[t]['w'],old[t]['count'],old[t]['terms']])
    assert terms<31020
    print('verified 13 quadratic systems with',terms,'terms')


class QuadTests(unittest.TestCase):
    def test_quad_only(self):
        with TemporaryDirectory() as tmp:
            dest = Path(tmp)
            (dest/'quadratics.json').write_bytes(Path('quadratics.json').read_bytes())
            audit(dest)
            self.assertEqual((dest/'audit.csv').read_bytes(),Path('audit.csv').read_bytes())


if __name__=='__main__':
    if len(sys.argv)==2 and Path(sys.argv[1]).is_dir():
        audit(Path(sys.argv[1]))
    else:
        unittest.main()
