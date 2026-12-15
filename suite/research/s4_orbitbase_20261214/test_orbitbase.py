"""Verify the pinned demographic counts and the public CLI on a rank-deficient example."""
from ast import literal_eval
import csv
from hashlib import sha256
import itertools
from pathlib import Path
import sys
import unittest

HERE=Path(__file__).resolve().parent


class OrbitTests(unittest.TestCase):
    def test_orbitbase(self):
        raw=(HERE/'sizes.csv').read_bytes()
        self.assertEqual(sha256(raw).hexdigest(),'a968ac3029f129a894a615ea4a7a3536ceb635b5026fdead6a8d058ce4634441')
        data=[{k:int(v) for k,v in row.items()} for row in csv.DictReader(raw.decode().splitlines())]
        self.assertEqual([r['q'] for r in data],[2,3,4,8,9,13])
        self.assertEqual(sum(r['cases'] for r in data),111229)
        for r in data:
            q=r['q']
            self.assertEqual(r['cases'],(13 if q==13 else 6)*(2**q-1))
            self.assertEqual(r['cases'],sum(r[f'k{k}'] for k in range(5)))
            self.assertEqual(r['closure2'],r['k4'])
            self.assertEqual((r['empty'],r['singleton']),(r['k0'],r['k1']))
            s=r['max_slots']
            self.assertEqual(r['max_rows'],s*(s-1)//2)
            self.assertEqual(r['max_bytes'],s*(s+r['max_rows']))
            if q!=13:self.assertEqual(s,q*(q+1)*(q+2)//6)
        self.assertEqual(data[-1]['defect'],11525)


def cli(directory):
    # A completely separate F4 model, basis 1,T with T^2 = T+1.
    def mul(a,b):
        z=(a if b&1 else 0)^(a<<1 if b&2 else 0)
        return z^7 if z&4 else z
    def dot(row,v):
        z=0
        for x,y in zip(row,v,strict=True):z^=mul(x,y)
        return z
    header,basis,*rest=(directory/'example').read_text().splitlines()
    assert header=='dimension 5 rank 3 slots 6 rows 15'
    basis=literal_eval(basis.split(' ',1)[1])
    maps=[literal_eval(r[4:]) for r in rest if r.startswith('map ')]
    rhs=[literal_eval(r[4:]) for r in rest if r.startswith('rhs ')]
    assert len(maps)==6 and len(rhs)==15 and len(basis)==5
    count=0
    for x,y,z in itertools.combinations_with_replacement(range(4),3):
        if x^y^z!=2:continue
        count+=1
        point=[2,mul(x,y)^mul(x,z)^mul(y,z),mul(mul(x,y),z)]
        v=[]
        for e in basis:
            val=1
            for a,b in zip(point,e,strict=True):
                for _ in range(b):val=mul(val,a)
            v.append(val)
        v.append(0)
        assert [dot(row,v) for row in maps]==[1,*point,*v[3:5]]
        assert [dot(row,v) for row in rhs]==[mul(a,b) for a,b in itertools.combinations_with_replacement(v[1:],2)]
    assert count==5
    assert (directory/'s4').read_text().splitlines()[0]=='dimension 57 rank 4 slots 57 rows 1596'


if __name__=='__main__':
    if len(sys.argv)>1:cli(Path(sys.argv.pop()))
    unittest.main()
