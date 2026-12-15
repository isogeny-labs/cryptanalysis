"""Direct determinant audit. Reads only equations and pinned reference data."""
import csv
from itertools import combinations_with_replacement as words
import json
from math import comb
from pathlib import Path
import sys
import unittest

sys.path.insert(0,str(Path('../multiset_seven_five_20261214').resolve()))
from test_seven_five import exact_rank, polynomial
from test_seven_cuts import N, evaluate, packed, combine, mul, sylvester, draw


def basis(w,d):
    return [u for k in range(d+1) for u in words(range(w),k)]


def decode(mons,rows):
    for r in rows:
        assert r and r[-1] and len(r)<=len(mons) and min(r)>=0 and max(r)<13
        yield polynomial(mons,r)


def multiples(polys,w,d,top=False):
    mons = basis(w,d) if not top else list(words(range(w),d))
    index = {u:i for i,u in enumerate(mons)}
    for p in polys:
        degree = max(map(len,p))
        if degree>d:
            continue
        mult = words(range(w),d-degree) if top else basis(w,d-degree)
        for v in mult:
            row = bytearray(len(index))
            for u,c in p.items():
                if not top or len(u)==degree:
                    row[index[tuple(sorted(u+v))]] = c
            yield row


def support(polys):
    return sum(map(len,polys))


def audit(dest):
    data = json.loads((dest/'equations.json').read_text())
    forms = data['forms']
    original, = [x['forms'] for x in json.loads(
        Path('../multiset_grid_degree_20261214/witnesses.json').read_text()) if x['width']==7]
    assert forms[:4]==original and data['omitted']==3 and data['seed']==775
    stream = draw(3)
    assert forms[4:]==[[next(stream) for _ in range(k)] for k in (31,16,16)]
    sites = list(words(range(13),3))
    cols = [bytes(x) for x in zip(*[((a+b+c)%13,(a*b+a*c+b*c)%13,a*b*c%13)
                                    for a,b,c in sites])]
    assert len(set(zip(*cols)))==N
    pool = [packed(evaluate(u,cols)) for u in basis(3,4)]
    cols.extend(combine([0]*4+f,pool) for f in forms)
    fibers = [[i for i,s in enumerate(sites) if not sylvester(s,t)] for t in range(13)]
    assert exact_rank(bytes(evaluate(u,cols)[i] for i in fibers[7])
                      for u in basis(3,4))==25
    with Path('../multiset_seven_four_20261214/audit.csv').open() as f:
        old = {int(x['t']):x for x in csv.DictReader(f) if x['variant']=='primary'}
    assert sorted(map(int,data['target']))==list(range(13))
    assert sorted(map(int,data['common']))==[6,8,9,10]
    common = []
    with (dest/'audit.csv').open('w',newline='') as f:
        writer = csv.writer(f,lineterminator='\n')
        writer.writerow('t n w h2 h3 common common_terms quads block cubics count terms span top2 top3 old_rows old_terms'.split())
        for w in (6,8,9,10):
            mons = basis(w,3)
            common.extend(decode(mons,data['common'][str(w)]))
            vals = [evaluate(u,cols) for u in mons]
            enc = list(map(packed,vals))
            h2 = comb(w+2,2)
            h3 = exact_rank(vals)
            assert exact_rank(vals[:h2])==h2
            assert all(max(map(len,p))==3 for p in common)
            assert exact_rank(multiples(common,w,3))==len(common)==len(mons)-h3
            assert all(not any(combine(r,enc)) for r in multiples(common,w,3))
            for t,indices in enumerate(fibers):
                n = len(indices)
                if not comb(w+1,2)<n<=h2:
                    continue
                assert n==int(old[t]['sites']) and n>w+1
                restricted = [bytes(v[i] for i in indices) for v in vals[:h2]]
                assert exact_rank(restricted)==n and exact_rank(restricted[:w+1])==w+1
                target = list(decode(mons,data['target'][str(t)]))
                quads = [p for p in target if max(map(len,p))==2]
                b = h2-n
                assert len(quads)==b
                block = exact_rank(combine(r,enc) for r in multiples(quads,w,3))
                assert block==(w+1)*b
                assert len(target)==b+h3-n-block
                polys = common+target
                rows = list(multiples(polys,w,3))
                assert all(not any(v[i] for i in indices)
                           for v in (combine(r,enc) for r in rows))
                span = exact_rank(rows)
                top2,top3 = [exact_rank(multiples(polys,w,d,True)) for d in (2,3)]
                assert span==len(mons)-n
                assert top2==b<comb(w+1,2) and top3==comb(w+2,3)
                writer.writerow([t,n,w,h2,h3,len(common),support(common),b,block,len(target)-b,
                                 len(target),support(target),span,top2,top3,old[t]['count'],old[t]['terms']])
    assert len((dest/'audit.csv').read_text().splitlines())==14


class TestCubicWidth(unittest.TestCase):
    def test_cubic_width(self):
        from tempfile import TemporaryDirectory
        with TemporaryDirectory() as tmp:
            dest = Path(tmp)
            (dest/'equations.json').write_bytes(Path('equations.json').read_bytes())
            audit(dest)
            self.assertEqual((dest/'audit.csv').read_bytes(),Path('audit.csv').read_bytes())


if __name__=='__main__':
    if len(sys.argv)==2 and Path(sys.argv[1]).is_dir():
        audit(Path(sys.argv[1]))
    else:
        unittest.main()
