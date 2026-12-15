"""Independent evaluation of the ambient certificates and every search trial."""
import csv
from itertools import combinations_with_replacement as words
import json
from math import comb
from pathlib import Path
from struct import unpack
import subprocess
import sys
import unittest

sys.path.insert(0,str(Path('../multiset_ambient_20261214').resolve()))
from test_ambient import sylvester,read

N = 455
H = [1,8,36,116,280,455]
REDUCE = bytes(i%13 for i in range(256))
SCALE = [bytes(i*c%13 for i in range(256)) for c in range(13)]


def rank(rows):
    # Forward site pivots. No carry between bytes since 12 + 12 < 256.
    pivots = {}
    for v in rows:
        while v.count(0)!=N:
            j = N-len(v.lstrip(b'\0'))
            if j not in pivots:
                unit = v.translate(SCALE[pow(v[j],-1,13)])
                pivots[j] = [int.from_bytes(unit.translate(SCALE[-k]),'little') for k in range(13)]
                break
            v = (int.from_bytes(v,'little')+pivots[j][v[j]]).to_bytes(N,'little').translate(REDUCE)
    return len(pivots)


def packed(row):
    buf = bytearray(2*N)
    buf[::2] = row
    return int.from_bytes(buf,'little')


def combine(coeffs,values):
    assert max(coeffs)<13 and not any(coeffs[len(values):])
    # Each 16-bit lane is at most 455 * 12 * 12.
    s = sum(x*y for x,y in zip(coeffs,values) if x)
    return bytes(a%13 for a in unpack('<455H',s.to_bytes(2*N,'little')))


def mul(a,b):
    return bytes(x*y%13 for x,y in zip(a,b))


def evaluate(word,cols):
    v = bytes([1])*N
    for i in word:
        v = mul(v,cols[i])
    return v


def ambient(dest,sites):
    forms, = [r['forms'] for r in json.loads(Path('../multiset_grid_degree_20261214/witnesses.json').read_text())
              if r['width']==7]
    rows = []
    for x,y,z in sites:
        u,v,r = (x+y+z)%13,(x*(y+z)+y*z)%13,x*y*z%13
        pool = [u**i*v**j*r**(d-i-j) for d in (2,3)
                for i in range(d,-1,-1) for j in range(d-i,-1,-1)]
        rows.append([u,v,r]+[sum(a*b for a,b in zip(f,pool))%13 for f in forms])
    cols = [bytes(c) for c in zip(*rows)]
    shared = json.loads((dest/'common.json').read_text())
    rules = iter(shared['rules'])
    bits = iter((dest/'draw7.sel').read_bytes())
    basis = []
    values = []
    with (dest/'draw7.bin').open('rb') as f:
        for d,h in enumerate(H+[N]):
            for w in words(range(7),d):
                v = evaluate(w,cols)
                bit = f.read(1)
                if bit==b'\1':
                    assert list(w)==shared['basis'][len(basis)]
                    basis.append(v)
                    values.append(packed(v))
                else:
                    tail = f.read(N)
                    assert bit==b'\0' and combine(tail,values)==v
                    if next(bits):
                        assert next(rules)==[list(w),list(tail.rstrip(b'\0'))]
            assert len(basis)==h
        assert not f.read(1)
    assert rank(basis)==N and next(rules,None) is None and next(bits,None) is None
    assert (dest/'draw7.sel').read_bytes().count(1)==127
    subprocess.run([dest/'graph',dest],input=b'draw7 7 6\n',stdout=subprocess.PIPE,check=True)
    mono = [packed(evaluate(w,cols)) for d in range(5) for w in words(range(3),d)]
    return basis,values,mono


def draw(t):
    mask = 2**64-1
    i = 0
    while True:
        i += 1
        x = (772+t+i*0x9e3779b97f4a7c15)&mask
        for shift,factor in [(30,0xbf58476d1ce4e5b9),(27,0x94d049bb133111eb)]:
            x = ((x ^ (x>>shift))*factor)&mask
        yield (x ^ (x>>31))%13


def chunks(path,size=N):
    raw = path.read_bytes()
    assert len(raw)%size==0 and max(raw)<13
    return iter(raw[i:i+size] for i in range(0,len(raw),size))


def audit(dest):
    sites = list(words(range(13),3))
    basis,values,mono = ambient(dest,sites)
    flags = chunks(dest/'flag.bin')
    cuts = chunks(dest/'cuts.bin')
    raw = chunks(dest/'quartics.bin',35)
    normals = chunks(dest/'normal.bin')
    assert rank(basis[:116]+[bytes(unpack('<455H',p.to_bytes(2*N,'little'))) for p in mono])==116
    equations = json.loads((dest/'equations.json').read_text())
    assert len(equations)==13
    trace = iter(read(dest/'search.csv'))
    with (dest/'audit.csv').open('w') as out:
        writer = csv.writer(out,lineterminator='\n')
        writer.writerow('t sites image baseline normal normalized count first_rank with_quartic extra with_cubic q_pair c_pair extra_cubic'.split())
        for t,row in zip(range(13),read(dest/'results.csv'),strict=True):
            meta = {k:int(v) for k,v in row.items()}
            target = bytes(sylvester(p,t) for p in sites)
            q = next(raw)
            assert any(q[20:]) and combine(q,mono)==target
            normal = next(d for d in (2,3,4) if rank(basis[:H[d]]+[target])==H[d])
            normalized = rank(mul(target,v) for v in basis[:H[6-normal]])
            a = next(normals)
            assert not any(a[116:]) and combine(a,values)==target
            assert normal==3 and normalized==116
            assert equations[t]['t']==t and equations[t]['normal']==list(a.rstrip(b'\0'))
            image = N-target.count(0)
            baseline = [mul(target,v) for v in basis[:36]]
            assert rank(baseline)==meta['baseline']==36
            assert (meta['t'],meta['rank'],meta['deficit'])==(t,image,image-36)
            dims = []
            for h in H[1:5]:
                restricted = (bytes(x if not y else 0 for x,y in zip(v,target)) for v in basis[:h])
                dims.append(h-rank(restricted))
            assert dims==[meta[k] for k in ('linear','quadratic','cubic','fourth')]
            linear,quad,cube,_ = dims
            assert linear==0
            low = []
            for i in range(cube):
                a,b = next(flags),next(flags)
                assert not any(a[36 if i<quad else 116:])
                assert combine(a,values)==mul(target,combine(b,values))
                low.append(a)
            assert rank(low)==cube
            coeffs = list(map(packed,low))
            count,nq = meta['count'],meta['quads']
            def bound(k):
                return min(k,quad)*280+max(k-quad,0)*116
            assert bound(count-1)<image<=bound(count)
            gen = draw(t)
            for trial in range(1,meta['trial']+1):
                blocks = []
                terms = 0
                for j in range(count):
                    limit = quad if j<nq else cube
                    a = combine(bytes(next(gen) for _ in range(limit)),coeffs)
                    v = combine(a,values)
                    if trial==meta['trial']:
                        assert next(cuts)==a
                        assert equations[t]['cuts'][j]==list(a.rstrip(b'\0'))
                        assert any(a[8:36] if j<nq else a[36:116])
                    terms += N-a.count(0)
                    blocks.append([mul(v,u) for u in basis[:280 if j<nq else 116]])
                got = rank(u for block in blocks for u in block)
                assert list(map(int,next(trace).values()))==[t,count,trial,nq,got]
                assert (got==image)==(trial==meta['trial'])
            assert terms==meta['terms'] and len(equations[t]['cuts'])==count
            assert nq*80+(count-nq)*28<175
            prefix = rank(baseline+[v for b in blocks[:-1] for v in b])
            extra = count-int(prefix==image)
            alt = [mul(target,u) for u in basis[:116]]
            with_cubic = rank(alt+[v for b in blocks[:-1] for v in b])
            q_pair = rank(baseline+blocks[0])
            c_pair = rank(alt+blocks[0])
            if quad==1:
                # The unique quadratic direction already covers the quartic block.
                assert t==7 and q_pair==280 and extra==3 and 280+116<image
                root = blocks[0][0]
                assert mul(root,root).translate(SCALE[4])==target
            else:
                assert bound(extra-1)+36<image
            extra_cubic = count-int(with_cubic==image)
            assert bound(extra_cubic-1)+116<image
            writer.writerow([t,N-image,image,36,normal,normalized,count,rank(blocks[0]),prefix,extra,
                             with_cubic,q_pair,c_pair,extra_cubic])
            print('verified',t,'minimum',count,'extra',extra,flush=True)
    assert all(next(it,None) is None for it in (flags,cuts,raw,trace,normals))


class SevenCutsTests(unittest.TestCase):
    def test_seven_cuts(self):
        self.assertEqual(comb(13,6)-N,1261)
        self.assertLess(3*116+36,398)
        self.assertLess(280+116,413)
        if DEST:
            audit(DEST)


DEST = None
if __name__=='__main__':
    if len(sys.argv)>1 and not sys.argv[1].startswith('-'):
        DEST = Path(sys.argv.pop(1))
    unittest.main()
