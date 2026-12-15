"""Check the nested list, all graph identities, and the degree cutoffs."""
import csv
from itertools import combinations_with_replacement as words
import json
from math import comb
from pathlib import Path
import subprocess
import sys
import unittest

parent = Path('../multiset_ambient_20261214')
sys.path.insert(0,str(parent.resolve()))
from test_ambient import sylvester, read


def forms():
    out = json.loads((parent/'forms.json').read_text())
    mask = 2**64-1
    for i in range(17):
        f = []
        for j in range(80):
            x = (767+(1+i*80+j)*0x9e3779b97f4a7c15)&mask
            for shift,mult in [(30,0xbf58476d1ce4e5b9),(27,0x94d049bb133111eb)]:
                x = ((x ^ (x>>shift))*mult)&mask
            f.append((x ^ (x>>31))%13)
        out.append(f)
    return out


def audit(d,coeffs):
    a = json.loads((d/'ambient.json').read_text())
    assert a['forms']==coeffs and a['ranks']==[455]
    assert a['omitted']==list(range(455,465))
    assert len(a['rules'])==4505 and all(len(row)==455 for row in a['rules'])
    assert sum(x!=0 for r in a['rules'] for x in r)==1885351
    assert sum(x!=0 for r in a['rules'][:10] for x in r)==4131
    blob = bytearray()
    for row in coeffs+a['rules']:
        blob.extend(row)
    projection = (d/'map.bin').read_bytes()
    assert len(projection)==35*455 and sum(bool(x) for x in projection)==10413
    blob.extend(projection)
    rows = (d/'rows.bin').read_bytes()
    assert len(rows)==13*15*455
    blob.extend(rows)
    sizes = []
    for t in range(13):
        q = bytes(sylvester(p,t) for p in words(range(13),3))
        blob.extend(q)
        sizes.append(q.count(0))
    result = subprocess.run([d/'verify'],input=blob,stdout=subprocess.PIPE,check=True)
    assert result.stdout==(d/'ranks.csv').read_bytes()
    return sizes,rows


def compare(d,sizes,rows):
    old = [r for r in read(Path('../multiset_enrich_20261214/summary.csv')) if r['cap']=='4']
    costs = read(d/'costs.csv')
    q = json.loads((d/'constraints.json').read_text())
    ranks = iter(read(d/'ranks.csv'))
    with (d/'summary.csv').open('w') as f:
        writer = csv.writer(f,lineterminator='\n')
        writer.writerow('t n affine needed steps terms uniform old_k old_steps old_terms'.split())
        for t,n,r,c,row in zip(range(13),sizes,old,costs,q,strict=True):
            assert (int(r['t']),int(r['n']),int(c['t']))==(t,n,t)
            assert bytes(row)==rows[15*t*455:(15*t+1)*455]
            assert int(c['degree'])==2 and int(c['terms'])==sum(bool(x) for x in row)
            assert int(c['translate'])==455*int(c['orbits'])
            m = 455-n
            needed = (m+29)//30
            assert 14<=needed<=15 and 30*(needed-1)<m<=30*needed
            counts = []
            for k in range(1,16):
                rec = next(ranks)
                reached = min(30*k,m)
                assert list(map(int,list(rec.values())[:6]))==[t,k,k,0,reached,max(0,reached-425)]
                counts.append(int(rec['terms']))
            writer.writerow([t,n,min(30,n),needed,2*(needed-1),counts[needed-1],counts[-1],
                             r['k'],r['steps'],r['terms']])
    assert next(ranks,None) is None


class QuadraticGridTests(unittest.TestCase):
    def test_quadratic_grid(self):
        coeffs = forms()
        self.assertEqual(json.loads(Path('forms.json').read_text()),coeffs)
        self.assertTrue(all(any(f[52:]) for f in coeffs[9:]))
        self.assertLess(comb(30,2),455)
        self.assertLess(comb(13,3),455)
        if DEST:
            sizes,rows = audit(DEST,coeffs)
            compare(DEST,sizes,rows)
            print('verified',4505*455,'rules at sites,',35*455,'orbit values and',195*455,'constraint values')


DEST = None
if __name__=='__main__':
    if len(sys.argv)>1 and not sys.argv[1].startswith('-'):
        DEST = Path(sys.argv.pop(1))
    unittest.main()
