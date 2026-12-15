"""Audit the two filtrations, Hilbert functions and torsion intervals."""
import csv
import io
from itertools import combinations_with_replacement as words
import json
from math import prod
from pathlib import Path
import subprocess
import sys
import unittest

parent = Path('../multiset_ambient_20261214')
sys.path.insert(0,str(parent.resolve()))
from test_ambient import sylvester


def evaluations(d):
    grid = list(words(range(13),3))
    forms = json.loads((parent/'forms.json').read_text())
    pool = [w for k in range(2,6) for w in words(range(3),k)]
    with (d/'evaluation.bin').open('wb') as stream:
        for x,y,z in grid:
            p = [(x+y+z)%13,(x*y+y*z+z*x)%13,x*y*z%13]
            v = [prod(p[i] for i in w)%13 for w in pool]
            aux = [sum(a*b for a,b in zip(v,f,strict=True))%13 for f in forms]
            stream.write(bytes(a*b*c%13 for a,b,c in words([1]+p+aux,3)))
        for t in range(13):
            stream.write(bytes(sylvester(p,t) for p in grid))


def check_squares(d):
    # Standard columns give coordinates in the quotient. The normal
    # form of a pivot column is minus the remaining row entries.
    masks = [i for i,w in enumerate(words(range(13),3))
             if w[0]==0 and w[1]==w[2] and w[1]>0]
    assert len(masks)==12
    with (d/'kernels.bin').open('rb') as stream:
        with (d/'profiles.csv').open() as profiles:
            for r in csv.DictReader(profiles):
                if r['cap']!='6':
                    continue
                basis = {}
                for _ in range(int(r['r3'])):
                    row = stream.read(455)
                    j = max(i for i,x in enumerate(row) if x)
                    assert row[j]==1 and j>=13 and j not in basis
                    basis[j] = row
                for j in masks:
                    if j in basis:
                        assert any(basis[j][13:j])
        assert stream.read()==b''


def report(path):
    with path.open() as stream:
        data = iter(list(csv.reader(stream)))
    assert next(data)==['t','cap','r0','r1','r2','r3']
    buf = io.StringIO()
    writer = csv.writer(buf,lineterminator='\n')
    writer.writerow('t degree input saturated torsion rank_h rank_h2 rank_h3 rank_h4'.split())
    for t in range(13):
        ranks = [[0]*4 for _ in range(3)]
        for cap in range(3,7):
            i,j,*r = map(int,next(data))
            assert (i,j)==(t,cap) and len(r)==4
            ranks.append(r)
        n = 455-ranks[6][3]
        assert 13<n<91
        assert ranks[3:6]==[[0,0,0,w] for w in (1,13,91)]
        assert ranks[6]==[0,0,91-n,455-n]
        # Each interval includes the birth degree and excludes its end.
        intervals = [(2,6,91-n),(3,6,273),(3,5,78),(3,4,12)]
        for i in range(7):
            k = min(i,3)
            slots = [1,13,91,455][k]
            h = slots-ranks[i][k]
            sat = slots-ranks[6][k]
            powers = []
            for j in range(i,i+5):
                rank = ranks[6][k]-ranks[min(j,6)][k]
                assert rank==sum(c for a,b,c in intervals if a<=i<=j<b)
                powers.append(rank)
            assert powers[0]==h-sat
            writer.writerow([t,i,h,sat,*powers])
    assert next(data,None) is None
    return buf.getvalue()


class FallTests(unittest.TestCase):
    def test_falls(self):
        expect = report(Path('profiles.csv'))
        if DEST:
            check_squares(DEST)
            evaluations(DEST)
            subprocess.run([DEST/'verify',DEST],check=True)
            for name in ('profiles.csv','independent.csv'):
                path = DEST/name
                self.assertEqual(path.read_bytes(),Path('profiles.csv').read_bytes())
                self.assertEqual(report(path),expect)
        self.assertEqual(expect,Path('hilbert.csv').read_text())


DEST = None
if __name__=='__main__':
    if len(sys.argv)>1 and not sys.argv[1].startswith('-'):
        DEST = Path(sys.argv.pop(1))
    unittest.main()
