"""Direct checks on the original triples. No quotient or packing imports."""
from collections import Counter, defaultdict
import csv
from itertools import combinations_with_replacement as words
import json
from math import comb
from pathlib import Path
import sys
from tempfile import TemporaryDirectory
import unittest

sys.path.insert(0,str(Path('../multiset_seven_cuts_20261214').resolve()))
from test_seven_cuts import N, evaluate, combine, packed, rank, sylvester, mul


from off_lines import obstruction


def audit(dest):
    data = json.loads((dest/'flag_shared.json').read_text())
    triples = list(words(range(13),3))
    points = [((a+b+c)%13,(a*b+a*c+b*c)%13,a*b*c%13) for a,b,c in triples]
    assert len(set(points))==N
    fibers = [{p for s,p in zip(triples,points) if not sylvester(s,t)} for t in range(13)]
    union = set.union(*fibers)
    counts = Counter(p for t in (4,8,11) for p in fibers[t])
    assert all(len(fibers[t])==55 for t in (4,8,11))
    assert sum(v>=2 for v in counts.values())==58
    assert len(union)==295 and len(fibers[2])==26
    mons = [w for d in range(13) for w in words(range(3),d)]
    pool = [evaluate(u,list(zip(*points))) for u in mons]
    obstruction(fibers,points,pool)
    enc = list(map(packed,pool))
    forms = {(j,b):v for j,b,v in data['forms']}
    assert len(forms)==len(data['forms'])==61 and len(data['decode'])==13
    vals = {}
    for key,v in forms.items():
        assert v[-1] and len(v)<=N and min(v)>=0 and max(v)<13
        vals[key] = combine(v,enc)
    domains = defaultdict(set)
    with (dest/'audit.csv').open('w') as f:
        out = csv.writer(f,lineterminator='\n')
        out.writerow('t n branch rows terms degree decode_terms'.split())
        for t,fiber in enumerate(fibers):
            n = len(fiber)
            decode = [tuple(p) for p in data['decode'][t]]
            assert len(decode)==n and set(decode)==fiber
            idx = [points.index(p) for p in decode]
            branch = 1 if t in (0,1,4,8) else 2
            coords = []
            deg = 0
            for j in range(1,n):
                key = (j,branch if 50<=j<=54 else 0)
                domains[key].update(idx)
                v = bytes(vals[key][i] for i in idx)
                assert v==bytes(j)+b'\1'+bytes(n-j-1)
                coords.append(v)
                deg = max(deg,len(mons[len(forms[key])-1]))
            for i,j in words(range(n-1),2):
                assert mul(coords[i],coords[j])==(coords[i] if i==j else bytes(n))
            inverse = [[row[0]]+[(x-row[0])%13 for x in row[1:]] for row in zip(*decode)]
            for j,p in enumerate(decode):
                assert tuple((r[0]+(r[j] if j else 0))%13 for r in inverse)==p
            out.writerow([t,n,branch if n>50 else 0,comb(n,2),comb(n,2)+n-1,deg,
                          sum(x!=0 for r in inverse for x in r)])
    assert domains.keys()==forms.keys()
    blocks = defaultdict(list)
    for key,indices in domains.items():
        blocks[tuple(sorted(indices))].append(key)
    with (dest/'degrees.csv').open('w') as f:
        out = csv.writer(f,lineterminator='\n')
        out.writerow('slot branch sites degree lower_rank terms'.split())
        for idx,keys in sorted(blocks.items(),key=lambda item:min(item[1])):
            def restrict(v):
                return bytes(v[i] for i in idx).ljust(N,b'\0')
            low = {}
            for key in sorted(keys):
                row = forms[key]
                d = len(mons[len(row)-1])
                if d not in low:
                    basis = [restrict(v) for v in pool[:comb(d+2,3)]]
                    low[d] = basis,rank(basis)
                basis,h = low[d]
                assert rank(basis+[restrict(vals[key])])==h+1
                out.writerow([*key,len(idx),d,h,len(row)-row.count(0)])
    print('degrees',Counter(len(mons[len(v)-1]) for v in forms.values()))


class SharedTests(unittest.TestCase):
    def test_indicator_flag(self):
        with TemporaryDirectory() as tmp:
            dest = Path(tmp)
            (dest/'flag_shared.json').write_bytes(Path('flag_shared.json').read_bytes())
            audit(dest)
            for name in ('audit.csv','degrees.csv'):
                self.assertEqual((dest/name).read_bytes(),Path(name).read_bytes())


if __name__=='__main__':
    if len(sys.argv)==2 and Path(sys.argv[1]).is_dir():
        audit(Path(sys.argv[1]))
    else:
        unittest.main()
