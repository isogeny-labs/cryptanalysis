"""Direct Sylvester evaluation, independent of the quotient and coloring."""
import csv
from collections import defaultdict
from itertools import combinations_with_replacement as words
import json
from math import comb
from pathlib import Path
import subprocess
import sys
from tempfile import TemporaryDirectory
import unittest

parent = Path('../multiset_dictionary_20261214')
sys.path.insert(0,str(parent.resolve()))
from test_dictionary import annihilators, N, evaluate, combine, packed, rank, sylvester, mul


def lower(fibers,points,pool,exe):
    left,right = ({0,1,5,12},{4,8,10,11})
    domain = lambda group:set().union(*(fibers[t] for t in group))
    assert not domain(left)&domain(right)
    active = left|right
    assert sum(58-len(fibers[t]) for t in active)==18
    sites = sorted(domain(active))
    assert len(sites)==212
    for triple in [(1,5,12),(4,8,11)]:
        assert sum(sum(p in fibers[t] for t in triple)>=2 for p in sites)==58
    indices = [points.index(p) for p in sites]
    rows = [bytes(v[i] for i in indices) for v in pool[:comb(12,3)]]
    checks = list(annihilators(rows,len(indices)))
    assert len(checks)==17
    data = []
    for p,v in zip(sites,zip(*checks),strict=True):
        data.extend([sum(1<<t for t in active if p in fibers[t]),*v])
    report = subprocess.check_output([exe],input=' '.join(map(str,data)),text=True)
    lines = report.splitlines()
    a,b,independent,forced,possible = map(int,lines[-1].split())
    assert a*b==independent+forced+possible and possible==len(lines)-1
    assert (a,b,independent,forced,possible)==(1918,1594,3052027,5245,20)
    supports = [set(map(int,line.split())) for line in lines[:-1]]
    for support in supports:
        assert all(sum(sites[i] in fibers[t] for i in support)==1 for t in active)
        cols = [bytes(r[i] for r in checks).ljust(N,b'\0') for i in support]
        h = rank(cols)
        assert all(rank(cols[:i]+cols[i+1:])==h for i in range(len(cols)))

    def maximum(options):
        if not options:
            return 0
        p,*rest = options
        return max(maximum(rest),1+maximum([q for q in rest if not p&q]))

    assert maximum(supports)==5
    print('degree nine',lines[-1],'packing',maximum(supports))
    return '\n'.join(line.rstrip() for line in lines)+'\n'


def audit(dest,exe):
    triples = list(words(range(13),3))
    points = [((a+b+c)%13,(a*b+a*c+b*c)%13,a*b*c%13) for a,b,c in triples]
    assert len(set(points))==N
    fibers = [{p for s,p in zip(triples,points) if not sylvester(s,t)} for t in range(13)]
    mons = [w for d in range(11) for w in words(range(3),d)]
    pool = [evaluate(u,list(zip(*points))) for u in mons]
    (dest/'survivors.txt').write_text(lower(fibers,points,pool,exe))
    data = json.loads((dest/'scaled.json').read_text())
    assert len(data['fibers'])==13 and len(data['forms'])==57
    enc = list(map(packed,pool))
    values = {}
    domains = defaultdict(set)
    heights = defaultdict(set)
    for j,v in enumerate(data['forms'],1):
        assert v[-1] and len(v)<=286 and min(v)>=0 and max(v)<13
        values[j] = combine(v,enc)
    with (dest/'audit.csv').open('w') as f:
        out = csv.writer(f,lineterminator='\n')
        out.writerow('t n rows terms degree nonunit decoder'.split())
        for t,fiber in enumerate(fibers):
            n = len(fiber)
            record = data['fibers'][t]
            decode = [tuple(p) for p in record['decode']]
            picks,scales = record['picks'],record['heights']
            assert len(decode)==n and set(decode)==fiber
            assert len(picks)==len(scales)==n-1 and picks==sorted(set(picks))
            assert min(scales)>0 and max(scales)<13
            idx = [points.index(p) for p in decode]
            coords = []
            for k,(j,a) in enumerate(zip(picks,scales),1):
                v = bytes(values[j][i] for i in idx)
                assert v==bytes(k)+bytes([a])+bytes(n-k-1)
                domains[j].update(idx)
                heights[j].add(a)
                coords.append(v)
            for i,j in words(range(n-1),2):
                rhs = bytes(scales[i]*x%13 for x in coords[i]) if i==j else bytes(n)
                assert mul(coords[i],coords[j])==rhs
            inv = [[r[0]]+[(x-r[0])*pow(a,-1,13)%13 for x,a in zip(r[1:],scales)]
                   for r in zip(*decode)]
            for i,p in enumerate(decode):
                assert tuple((r[0]+sum(x*v[i] for x,v in zip(r[1:],coords)))%13 for r in inv)==p
            degree = max(len(mons[len(data['forms'][j-1])-1]) for j in picks)
            out.writerow([t,n,comb(n,2),comb(n,2)+n-1,degree,sum(a!=1 for a in scales),
                          sum(c!=0 for r in inv for c in r)])
    assert values.keys()==domains.keys()
    with (dest/'degrees.csv').open('w') as f:
        out = csv.writer(f,lineterminator='\n')
        out.writerow('key sites degree lower_rank heights terms'.split())
        for j,row in enumerate(data['forms'],1):
            idx = sorted(domains[j])
            def restrict(v):
                return bytes(v[i] for i in idx).ljust(N,b'\0')
            d = len(mons[len(row)-1])
            low = [restrict(v) for v in pool[:comb(d+2,3)]]
            h = rank(low)
            assert rank(low+[restrict(values[j])])==h+1
            out.writerow([j,len(idx),d,h,len(heights[j]),len(row)-row.count(0)])


EXE = None


class ScaledTests(unittest.TestCase):
    def test_scaled(self):
        if not EXE:
            self.skipTest('use ./replay.sh to compile the degree-nine verifier')
        with TemporaryDirectory() as tmp:
            dest = Path(tmp)
            (dest/'scaled.json').write_bytes(Path('scaled.json').read_bytes())
            audit(dest,EXE)
            for name in ('audit.csv','degrees.csv','survivors.txt'):
                self.assertEqual((dest/name).read_bytes(),Path(name).read_bytes())


if __name__=='__main__':
    if len(sys.argv)==2 and Path(sys.argv[1]).is_file():
        EXE=sys.argv.pop(1)
    unittest.main()
