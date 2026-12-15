"""Independent rank audit and pointwise verification of exported graph rules."""
import csv
import hashlib
from itertools import combinations_with_replacement as words, groupby
import json
from math import comb
from pathlib import Path
from struct import unpack
import sys
import unittest

N = 455
BREAKS = {3:12,4:8,5:6,6:5,8:4,12:3,29:2,454:1}
FRAME = '0 1 2 3 4 5 6 13 14 15 16 17 18 25 26 27 28 29 36 37 38 39 71 47 48 55 56 63 107 93'
REDUCE = bytes(i%13 for i in range(256))
SCALE = [bytes(i*c%13 for i in range(256)) for c in range(13)]


def coordinates():
    forms = json.loads(Path('../multiset_quadratic_grid_20261214/forms.json').read_text())
    assert [len(f) for f in forms] == [52]*9+[80]*17
    assert all(any(f[-(21 if i<9 else 28):]) for i,f in enumerate(forms))
    rows = []
    for z in range(13):
        for y in range(z+1):
            for x in range(y+1):
                u,v,r = (x+y+z)%13, (x*y+(x+y)*z)%13, x*y*z%13
                pool = [u**i*v**j*r**(d-i-j) for d in range(2,7)
                        for i in range(d,-1,-1) for j in range(d-i,-1,-1)]
                rows.append(((x,y,z),[u,v,r]+[sum(a*b for a,b in zip(f,pool))%13 for f in forms]))
    cols = [bytes(c) for c in zip(*(row for _,row in sorted(rows)))]
    digest = Path('../multiset_affine_grid_20261214/outputs.sha256').read_text().split()[0]
    assert hashlib.sha256((FRAME+' \n').encode()).hexdigest()==digest
    off = sorted(set(range(N))-set(map(int,FRAME.split())))
    assert len(off)==425
    return cols+[bytes(i)+b'\x01'+bytes(N-1-i) for i in off],off


def evaluate(w,cols,off):
    if w and w[-1]>=29:
        assert len(w)<=2
        i = off[w[-1]-29]
        return cols[w[-1]].translate(SCALE[cols[w[0]][i]])
    v = bytes([1])*N
    for j in w:
        v = bytes(x*y%13 for x,y in zip(v,cols[j]))
    return v


def rank(rows):
    # Reverse site pivot order. Each byte sum is at most 24, so no carries.
    pivots = {}
    for v in rows:
        while v.count(0)!=N:
            j = len(v.rstrip(b'\0'))-1
            if j not in pivots:
                unit = v.translate(SCALE[pow(v[j],-1,13)])
                pivots[j] = [int.from_bytes(unit.translate(SCALE[-k]),'little') for k in range(13)]
                break
            v = (int.from_bytes(v,'little')+pivots[j][v[j]]).to_bytes(N,'little').translate(REDUCE)
    return len(pivots)


def audit_table(dest,tag,width,profile,cols,off):
    basis,packed = [],[]
    heads = terms = 0
    with (dest/f'{tag}{width}.bin').open('rb') as stream:
        for degree,row in enumerate(profile):
            for w in words(range(width),degree):
                value = evaluate(w,cols,off)
                mark = stream.read(1)
                if mark==b'\x01':
                    basis.append(value)
                    buf = bytearray(2*N)
                    buf[::2] = value
                    packed.append(int.from_bytes(buf,'little'))
                    continue
                assert mark==b'\0'
                c = stream.read(N)
                assert len(c)==N and not any(c[len(basis):])
                heads += 1
                terms += 1+N-c.count(0)
                if c.count(0)==N:
                    assert value.count(0)==N
                else:
                    assert max(c)<13
                    # 455*12*12 = 65520. Every 16-bit site lane is exact.
                    s = sum(a*b for a,b in zip(c,packed) if a)
                    assert value==bytes(x%13 for x in unpack('<455H',s.to_bytes(2*N,'little')))
            assert list(map(int,row[2:]))==[degree,len(basis),heads,terms]
            assert heads+len(basis)==comb(width+degree,degree)
        assert not stream.read(1)
    assert rank(basis)==len(basis)==N
    d = BREAKS[width]+int(tag=='original' and width==5)
    assert len(profile)==d+2 and int(profile[d-1][3])<N and int(profile[d][3])==N


def read(path):
    with path.open() as f:
        return list(csv.reader(f))[1:]


def audit(dest):
    cols,off = coordinates()
    for q,s,w,d,r in (map(int,row) for row in read(dest/'search.csv')):
        assert q==1 and 10<=s<=13
        chosen = cols.copy()
        chosen.insert(4,chosen.pop(s+2))
        assert rank(evaluate(word,chosen,off) for k in range(d+1)
                    for word in words(range(w),k))==r
    moved = cols.copy()
    moved.insert(4,moved.pop(15))
    seen = []
    for (tag,w),rows in groupby(read(dest/'profile.csv'),key=lambda r:(r[0],int(r[1]))):
        seen.append((tag,w))
        audit_table(dest,tag,w,list(rows),moved if tag=='moved' else cols,off)
    assert seen==[(tag,w) for tag in ['original','moved'] for w in BREAKS
                  if tag=='moved' or w not in (3,454)]


class GridWidthTests(unittest.TestCase):
    def test_grid_width(self):
        for width in range(3,455):
            d = BREAKS[max(w for w in BREAKS if w<=width)]
            self.assertLess(comb(width+d-1,d-1),N)
            self.assertGreaterEqual(comb(width+d,d),N)
        self.assertEqual(comb(11,6)-2*6,450)
        self.assertEqual(comb(11,6)-6-1,N)
        if DEST:
            audit(DEST)


DEST = None
if __name__=='__main__':
    if len(sys.argv)>1 and not sys.argv[1].startswith('-'):
        DEST = Path(sys.argv.pop(1))
    unittest.main()
