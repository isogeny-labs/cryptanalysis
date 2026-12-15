"""Certificate of prefix optimality and graded changes."""
import csv
import io
from itertools import combinations_with_replacement as words
import json
from math import prod
from pathlib import Path
import subprocess
import sys
import unittest

import design
parent = Path('../multiset_ambient_20261214')
sys.path.insert(0,str(parent.resolve()))
from test_ambient import sylvester


def grid(d,multipliers):
    grid = list(words(range(13),3))
    forms = json.loads((parent/'forms.json').read_text())
    pool = [w for k in range(2,6) for w in words(range(3),k)]
    table = []
    for x,y,z in grid:
        p = [(x+y+z)%13,(x*y+y*z+z*x)%13,x*y*z%13]
        v = [prod(p[i] for i in w)%13 for w in pool]
        p += [sum(a*b for a,b in zip(v,f,strict=True))%13 for f in forms]
        b = [a*b*c%13 for a,b,c in words([1]+p,3)]
        table.append(b+[prod(p[i] for i in w)%13 for w in multipliers])
    sizes = []
    with (d/'eval.bin').open('wb') as stream:
        for column in zip(*table):
            stream.write(bytes(column))
        for t in range(13):
            q = bytes(sylvester(p,t) for p in grid)
            stream.write(q)
            sizes.append(q.count(0))
    return sizes


def read(path):
    with path.open() as f:
        return list(csv.DictReader(f))


def summary(d,ms,sizes):
    rows = (d/'rows.bin').read_bytes()
    assert len(rows)==13*33*455
    ranks = iter(read(d/'ranks.csv'))
    costs = iter(read(d/'cost.csv'))
    result = io.StringIO()
    writer = csv.writer(result,lineterminator='\n')
    writer.writerow('t n cap k steps terms H3 H4 H5 T2 T3 T4 exponent'.split())
    for t,n in enumerate(sizes):
        m = 455-n
        count = (m+12)//13
        assert (m+90)//91==5 and 31<=count<=33
        total = 0
        seen = set()
        for k,w in enumerate(ms,1):
            a,c = next(ranks),next(costs)
            start = (33*t+k-1)*455
            total += sum(x!=0 for x in rows[start:start+455])
            seen.update(tuple(w[:i]) for i in range(1,len(w)+1))
            assert list(map(int,c.values()))==[t,k,len(seen),total]
            r = min(13*k,m)
            quad = max(0,r-364)+int(t==10 and k==28)
            s = 91*k-k*(k-1)//2 if k<5 else m
            assert list(map(int,a.values()))==[t,k,k,0,r,quad,s,max(0,s-364)]
            if k==5 or k==count:
                cap = 5 if k==5 else 4
                h3,h4,h5 = 455-k,455-r,455-s
                assert (h4==n)==(cap==4) and h5==n
                width = 13 if cap==4 else 91
                assert (k-1)*width < m <= k*width
                writer.writerow([t,n,cap,k,len(seen),total,h3,h4,h5,91-n,h3-n,h4-n,cap-2])
        assert len(seen)==70
    assert next(ranks,None) is None and next(costs,None) is None
    return result.getvalue()


class EnrichTests(unittest.TestCase):
    def test_enrich(self):
        ms = json.loads(Path('list.json').read_text())
        self.assertEqual(ms,design.design(0))
        self.assertEqual(len({tuple(sorted(w+list(v))) for w in ms
                              for k in range(2) for v in words(range(12),k)}),429)
        if DEST:
            sizes = grid(DEST,ms)
            subprocess.run([DEST/'verify',DEST],check=True)
            self.assertEqual((DEST/'independent.csv').read_bytes(),(DEST/'ranks.csv').read_bytes())
            expected = [455-int(r['r3']) for r in read(Path('../multiset_falls_20261214/profiles.csv'))
                        if r['cap']=='6']
            self.assertEqual(sizes,expected)
            report = summary(DEST,ms,sizes)
            (DEST/'summary.csv').write_text(report)
            print('verified all 429 prefixes and',429*455,'values')


DEST = None
if __name__=='__main__':
    if len(sys.argv)>1 and not sys.argv[1].startswith('-'):
        DEST = Path(sys.argv.pop(1))
    unittest.main()
