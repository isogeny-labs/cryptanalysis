"""Deterministic forms and independent constraints by Sylvester determinants."""
import csv
from itertools import combinations_with_replacement as words, permutations
import json
from math import comb, prod
from pathlib import Path
import subprocess
import sys
import unittest


def coefficients():
    mask = 2**64-1
    for i in range(1,469):
        x = (764+i*0x9e3779b97f4a7c15)&mask
        for shift,mult in [(30,0xbf58476d1ce4e5b9),(27,0x94d049bb133111eb)]:
            x = ((x ^ (x>>shift))*mult)&mask
        yield (x ^ (x>>31))%13


def forms():
    values = list(coefficients())
    return [values[i:i+52] for i in range(0,468,52)]


def sylvester(p,t):
    def quadratic(x,y):
        return [(x-y)**2,-2*(x+y)*(x*y+1)-4,(x*y-1)**2-4*(x+y)]
    x,y,z = p
    f,g = quadratic(x,y),quadratic(z,t)
    matrix = [f+[0],[0]+f,g+[0],[0]+g]
    total = 0
    for perm in permutations(range(4)):
        inv = sum(i>j for k,i in enumerate(perm) for j in perm[k+1:])
        total += (-1)**inv * prod(matrix[i][j] for i,j in enumerate(perm))
    return total%13


def read(path):
    with path.open() as stream:
        return list(csv.DictReader(stream))


def evaluation_rank(coeffs):
    pool = [w for d in range(2,6) for w in words(range(3),d)]
    pivots = {}
    for x,y,z in words(range(13),3):
        p = [(x+y+z)%13,(x*y+y*z+z*x)%13,x*y*z%13]
        vals = [prod(p[i] for i in w)%13 for w in pool]
        p.extend(sum(a*b for a,b in zip(row,vals,strict=True))%13 for row in coeffs)
        # Using a constant as the first factor pads shorter monomials.
        row = [a*b*c%13 for a,b,c in words([1]+p,3)]
        for i in range(len(row)):
            if not row[i]:
                continue
            if i not in pivots:
                inv = pow(row[i],-1,13)
                pivots[i] = [inv*t%13 for t in row[i:]]
                break
            row[i:] = [(a-row[i]*b)%13 for a,b in zip(row[i:],pivots[i])]
    return len(pivots)


class AmbientTests(unittest.TestCase):
    def test_ambient(self):
        self.assertEqual(comb(12+3,3),455)
        self.assertLess(comb(11+3,3),455)
        self.assertEqual(comb(12,3)+comb(11,3),385)
        self.assertTrue(all(any(v[31:]) for v in forms()))
        coeffs = json.loads(Path('forms.json').read_text())
        self.assertEqual(coeffs,forms())
        self.assertEqual(evaluation_rank(coeffs),455)
        targets = [[sylvester(p,t) for p in words(range(13),3)] for t in range(13)]
        ref = read(Path('../multiset_localized_20261214/costs.csv'))
        for t,y,r in zip(range(13),targets,ref,strict=True):
            self.assertEqual((t,y.count(0)),(int(r['t']),int(r['n'])))
        if DEST is None:
            return
        setup = json.loads((DEST/'ambient.json').read_text())
        self.assertEqual(setup['ranks'],[455])
        self.assertEqual(setup['forms'],forms())
        self.assertEqual(len(setup['rules']),1365)
        constraints = json.loads((DEST/'constraints.json').read_text())
        report = read(DEST/'costs.csv')
        for t,row,r in zip(range(13),constraints,report,strict=True):
            assert t==int(r['t']) and int(r['translate'])==455*int(r['orbits'])
            assert int(r['terms'])==sum(x!=0 for x in row)
            assert int(r['degree'])==3 and any(row[91:])
        data = bytearray()
        for row in forms()+setup['rules']:
            data.extend(row)
        data.extend((DEST/'map.bin').read_bytes())
        for row in constraints+targets:
            assert len(row)==455
            data.extend(row)
        assert all(len(r)==455 for r in setup['rules'])
        assert sum(bool(v) for row in setup['rules'] for v in row)==572017
        assert sum(bool(v) for v in (DEST/'map.bin').read_bytes())==6352
        subprocess.run([DEST/'verify'],input=data,check=True)
        print('Verified',455*1365,'reductions,',455*35,'translator values and',455*13,'target values')


DEST = None
if __name__=='__main__':
    if len(sys.argv)>1 and not sys.argv[1].startswith('-'):
        DEST = Path(sys.argv.pop(1))
    unittest.main()
