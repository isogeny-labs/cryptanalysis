"""Check sharpness across all widths and independently audit the constructors."""
import csv
import json
from math import comb
from pathlib import Path
import subprocess
import sys
import unittest

PARENT = Path('../multiset_quadratic_grid_20261214/forms.json')


def count(d):
    return comb(d+3,3)


def min_degree(w,d):
    # Elementary degree d*t through graph degree d must reach twelve.
    t = (12+d-1)//d
    if w==4:
        # One degree-four graph relation times all monomials through four.
        assert comb(12,8)-comb(8,4)<455
        return 5
    if w in (5,6):
        # Two independent spaces of affine multiples.
        assert comb(w+d,d)-2*(w+1)<455
        return d
    if d in (3,4):
        # Only pure auxiliary products of length d can lie above this cut.
        if count((d-1)*t+1)+comb(w-3+d-1,d)<455:
            return t+1
    return t


def verify(dest):
    original = json.loads(PARENT.read_text())
    moved = original.copy()
    moved.insert(1,moved.pop(12))
    rows = json.loads((dest/'witnesses.json').read_text())
    expected = {('nested',i) for i in [3,4,5,6,8,12,29]}
    expected.update([('original',6),('original',12)])
    expected.update([('draw',i) for i in [7,8,10,14]])
    assert {(r['tag'],r['width']) for r in rows}==expected and len(rows)==13
    blob = bytearray()
    for r in rows:
        w = r['width']
        assert len(r['forms'])==w-3
        if r['tag']=='draw':
            assert r['seed']==770
        else:
            assert r['forms']==(moved if r['tag']=='nested' else original)[:w-3]
        d = len(r['ranks'])-1
        assert comb(w+d-1,d-1)<455<=comb(w+d,d)
        blob.extend([w,d])
        for form in r['forms']:
            assert len(form) in (16,31,52,80)
            blob.append(len(form))
            blob.extend(form)
        assert len(r['extension'])==454-w
    audit = subprocess.run([dest/'verify'],input=blob,stdout=subprocess.PIPE,check=True)
    for line,r in zip(audit.stdout.splitlines(),rows,strict=True):
        assert list(map(int,line.split()))==r['ranks']+r['extension']
    with (dest/'frontier.csv').open() as f:
        table = list(csv.reader(f))[1:]
    assert len(table)==452
    running = 0
    for width,row in enumerate(table,3):
        w,D,free,independent,nf,ni,prior = map(int,row)
        assert w==width and comb(w+D-2,D-2)<455<=comb(w+D-1,D-1)
        assert free==min_degree(w,D-1)
        running = max(running,free)
        capacity = next(k for k in range(1,13) if count(k)>w)
        assert independent==max(free,capacity)
        assert nf==running and ni==max(running,capacity)
        assert prior==(running if w<30 else 12)


class DegreeTests(unittest.TestCase):
    def test_grid_degree(self):
        self.assertEqual([min_degree(w,d) for w,d in
                          [(4,8),(5,6),(6,5),(7,5),(8,4),(10,4),(12,3),(14,3)]],
                         [5,6,5,3,4,3,5,4])
        if DEST:
            verify(DEST)


DEST = None
if __name__=='__main__':
    if len(sys.argv)>1 and not sys.argv[1].startswith('-'):
        DEST = Path(sys.argv.pop(1))
    unittest.main()
