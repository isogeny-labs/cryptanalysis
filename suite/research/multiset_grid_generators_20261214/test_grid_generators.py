"""Pointwise verification, direct rank audit and support accounting."""
import csv
import hashlib
from itertools import combinations_with_replacement as words
import json
from math import comb
from pathlib import Path
from struct import unpack
import subprocess
import sys
import unittest

parent = Path('../multiset_grid_width_20261214')
sys.path.insert(0,str(parent.resolve()))
from test_grid_width import FRAME, rank

N = 455


def cases():
    points = sorted((x,y,z) for z in range(13) for y in range(z+1) for x in range(y+1))
    rows = []
    for x,y,z in points:
        u,v,r = (x+y+z)%13,(x*(y+z)+y*z)%13,x*y*z%13
        pool = [u**i*v**j*r**(d-i-j)%13 for d in range(2,13)
                for i in range(d,-1,-1) for j in range(d-i,-1,-1)]
        rows.append([u,v,r]+pool)
    data = json.loads(Path('../multiset_grid_degree_20261214/witnesses.json').read_text())
    for case in data:
        cols = [bytes(c) for c in zip(*(p[:3] for p in rows))]
        for f in case['forms']:
            cols.append(bytes(sum(a*b for a,b in zip(f,row[3:]))%13 for row in rows))
        yield case['tag']+str(case['width']),case['ranks'],cols
        if len(cols)==29:
            prefix = cols
            extra = case['extension']
    frame = set(map(int,FRAME.split()))
    yield 'indicator',[1,N],prefix+[bytes(i)+b'\1'+bytes(N-i-1) for i in range(N) if i not in frame]
    yield 'graded',[1,N],prefix+[bytes(row[i+3] for row in rows) for i in extra]


def check_table(dest,name,ranks,cols,products):
    width = len(cols)
    basis,packed = [],[]
    kernel = prev = 0
    profile = []
    masks = []
    with (dest/(name+'.bin')).open('rb') as stream, (dest/(name+'.sel')).open('rb') as selection:
        for d,expected in enumerate(ranks+[N]):
            mask = []
            heads = terms = keep = cost = 0
            for w in words(range(width),d):
                v = bytes([1])*N
                for i in w:
                    v = bytes(x*y%13 for x,y in zip(v,cols[i]))
                mark = stream.read(1)
                if mark==b'\1':
                    basis.append(v)
                    buf = bytearray(2*N)
                    buf[::2] = v
                    packed.append(int.from_bytes(buf,'little'))
                    continue
                assert mark==b'\0'
                bit = selection.read(1)
                assert bit in (b'\0',b'\1')
                c = stream.read(N)
                assert len(c)==N and not any(c[len(basis):])
                weight = 1+N-c.count(0)
                if weight==1:
                    assert v.count(0)==N
                else:
                    assert max(c)<13
                    # No carries between sites as 455 * 12 * 12 < 65536.
                    s = sum(a*b for a,b in zip(c,packed) if a)
                    assert v==bytes(x%13 for x in unpack('<455H',s.to_bytes(2*N,'little')))
                mask.append(str(bit[0]))
                heads += 1
                terms += weight
                keep += bit[0]
                cost += bit[0]*weight
            assert len(basis)==expected and len(basis)+kernel+heads==comb(width+d,d)
            pure,lift = next(products)
            top = lift-kernel
            assert keep==heads-top
            if heads:
                masks.append([name,d,heads,'all' if heads==keep else 'none' if not keep else ''.join(mask)])
            profile.append([name,width,d,expected,kernel+heads,heads,top,width*prev-top,
                            pure,width*kernel-pure,lift,(width+1)*kernel-lift,keep,terms,cost])
            kernel += heads
            prev = heads
        assert not stream.read(1) and not selection.read(1)
    assert rank(basis)==len(basis)==N
    return profile,masks


def audit(dest):
    jobs = list(cases())
    assert len(jobs)==15
    requests = ''.join(f'{name} {len(cols)} {len(ranks)}\n' for name,ranks,cols in jobs)
    result = subprocess.run([dest/'verify',dest],input=requests,text=True,stdout=subprocess.PIPE,check=True)
    products = (tuple(map(int,s.split())) for s in result.stdout.splitlines())
    old = {path:digest for digest,path in (s.split() for s in (parent/'tables.sha256').read_text().splitlines())}
    selections = []
    with (dest/'profile.csv').open() as f:
        rows = csv.reader(f)
        next(rows)
        with (dest/'summary.csv').open('w') as out:
            summary = csv.writer(out,lineterminator='\n')
            summary.writerow('case width regularity max_generator full selected terms cost'.split())
            for name,ranks,cols in jobs:
                prior = name.replace('nested','moved').replace('indicator','moved454')+'.bin'
                if prior in old:
                    assert hashlib.sha256((dest/(name+'.bin')).read_bytes()).hexdigest()==old[prior]
                block,masks = check_table(dest,name,ranks,cols,products)
                selections.extend(masks)
                for row in block:
                    assert next(rows)==list(map(str,row))
                summary.writerow([name,len(cols),len(ranks),max(r[2] for r in block if r[12]),
                                  block[-1][4],*[sum(r[j] for r in block) for j in [12,13,14]]])
                print('verified',name,flush=True)
        assert next(rows,None) is None and next(products,None) is None
    with (dest/'selection.csv').open('w') as f:
        out = csv.writer(f,lineterminator='\n')
        out.writerow(['case','degree','heads','mask'])
        out.writerows(selections)


class GeneratorTests(unittest.TestCase):
    def test_grid_generators(self):
        self.assertEqual(len(list(cases())),15)
        if DEST:
            audit(DEST)


DEST = None
if __name__=='__main__':
    if len(sys.argv)>1 and not sys.argv[1].startswith('-'):
        DEST = Path(sys.argv.pop(1))
    unittest.main()
