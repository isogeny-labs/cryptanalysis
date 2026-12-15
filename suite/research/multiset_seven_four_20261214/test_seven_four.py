"""Check the smaller graph directly, including the unreduced polynomial spans."""
import csv
from itertools import combinations_with_replacement as words
import json
from math import comb
from pathlib import Path
import sys
import unittest

last = Path('../multiset_seven_five_20261214')
sys.path.insert(0,str(last.resolve()))
from test_seven_five import exact_rank, homogeneous, polynomial, block
from test_seven_cuts import H,N,ambient,chunks,combine,draw,mul,packed,rank,read,sylvester


def patterns(b,m,whole):
    for k in range(1,30):
        valid = []
        for r in range(min(k,b)+1):
            q = min(whole,36*r-comb(r,2))
            for c in range(k-r+1):
                d = k-r-c
                if q+8*c+d>=m:
                    valid.append((2,)*r+(3,)*c+(4,)*d)
        if valid:
            return sorted(valid)
    raise AssertionError('no pattern')


def span(polys):
    mons = [w for d in range(5) for w in words(range(7),d)]
    index = {w:i for i,w in enumerate(mons)}
    for p in polys:
        degree = max(map(len,p))
        for d in range(5-degree):
            for multiplier in words(range(7),d):
                v = bytearray(330)
                for w,c in p.items():
                    v[index[tuple(sorted(w+multiplier))]] = c%13
                yield v


def check_trace(trace,t,count,nq,trials,low,b,c,basis,values,target,m,fixed):
    gen = draw(t+2)
    coeffs = list(map(packed,low))
    for trial in range(1,trials+1):
        vectors = [(target,4)] if fixed else []
        rows = []
        for j in range(count):
            v = combine(bytes(next(gen) for _ in range(b if j<nq else c)),coeffs)
            vectors.append((combine(v,values),2 if j<nq else 3))
            rows.append(list(v.rstrip(b'\0')))
        reached = block(vectors,4,basis)
        assert list(map(int,next(trace).values()))==[t,count,trial,nq,reached]
        assert reached<=m and (trial==trials or reached<m)
    return rows,reached


def audit(dest):
    sites = list(words(range(13),3))
    basis,values,mono = ambient(dest,sites)
    graph = json.loads((dest/'common4.json').read_text())
    full = json.loads((dest/'common.json').read_text())
    B = graph['basis']
    assert B==full['basis'][:280]
    assert graph['rules']==[r for r in full['rules'] if len(r[0])<=4]
    common = []
    for head,tail in graph['rules']:
        p = polynomial(B,tail)
        p[tuple(head)] = -1
        common.append(p)
    assert len(common)==22 and exact_rank(span(common))==50
    old = json.loads((last/'equations.json').read_text())
    primary = json.loads((dest/'equations.json').read_text())
    alternatives = {r['t']:r for r in json.loads((dest/'alternatives.json').read_text())}
    mixed = {int(r['t']):r for r in read(dest/'mixed.csv')}
    assert set(mixed)==set(alternatives)=={2,3,4,6,8,9,11}
    flags = chunks(dest/'flag.bin')
    trace = iter(read(dest/'search.csv'))
    raw = chunks(dest/'quartics.bin',35)
    with (dest/'audit.csv').open('w') as f:
        writer = csv.writer(f,lineterminator='\n')
        writer.writerow('t variant sites need quad_rank old_rows old_terms old_at4 old_at5 count terms span4 top3 top4'.split())
        for t,meta,prior,first in zip(range(13),read(dest/'results.csv'),old,primary,strict=True):
            target = bytes(sylvester(p,t) for p in sites)
            q = next(raw)
            assert combine(q,mono)==target
            size = target.count(0)
            assert first['t']==prior['t']==int(meta['t'])==t
            assert first['normal']==prior['normal'] and combine(first['normal'],values)==target
            linear,b,c,m = [h-rank(bytes(x if y==0 else 0 for x,y in zip(v,target))
                                  for v in basis[:h]) for h in H[1:5]]
            assert linear==0 and c==116-size and m==280-size
            low = []
            for i in range(c):
                a,h = next(flags),next(flags)
                assert not any(a[36 if i<b else 116:])
                assert combine(a,values)==mul(target,combine(h,values))
                low.append(a)
            assert rank(low)==c
            whole = block([(combine(a,values),2) for a in low[:b]],4,basis)
            if b>=9:
                assert whole==m-12
                _,failed = check_trace(trace,t,8,8,64,low,b,c,basis,values,target,m,False)
                assert failed<m
            prior_vectors = [(combine(a,values),2 if len(a)<=36 else 3) for a in prior['cuts']]
            old4 = block(prior_vectors,4,basis)
            old5 = block(prior_vectors,5,basis)
            assert old4<m and old5==N-size
            configs = [('primary',meta,first)]
            if t in mixed:
                configs.append(('mixed',mixed[t],alternatives[t]))
            found = []
            for name,info,eq in configs:
                assert list(map(int,list(info.values())[:5]))==[t,m,b,c,whole]
                count,nq,trial,terms = map(int,list(info.values())[5:])
                fixed = eq.get('elementary_quartic',[])
                assert not fixed or bytes(fixed)==q
                rows,got = check_trace(trace,t,count,nq,trial,low,b,c,basis,values,target,m,fixed)
                assert rows==eq['cuts'] and got==m
                assert terms==sum(bool(x) for a in rows for x in a)
                polys = [polynomial(B,a) for a in rows]
                if fixed:
                    polys.append(polynomial([w for d in range(5) for w in words(range(3),d)],q))
                    terms += len(q)-q.count(0)
                found.append(tuple(max(map(len,p)) for p in polys))
                joined = common+polys
                rank4 = exact_rank(span(joined))
                top3,top4 = (exact_rank(homogeneous(joined,d)) for d in (3,4))
                assert rank4==330-size and top3<84 and top4==210
                writer.writerow([t,name,size,m,whole,len(prior_vectors),sum(bool(x) for a in prior['cuts'] for x in a),
                                 old4,old5,len(polys),terms,rank4,top3,top4])
            assert sorted(found)==patterns(b,m,whole)
            print('verified',t,size,len(configs),flush=True)
    assert all(next(it,None) is None for it in (raw,flags,trace))


class FourTests(unittest.TestCase):
    def test_seven_four(self):
        self.assertEqual(patterns(10,254,242),[(2,)*8+(3,)*2,(2,)*7+(3,)*3])
        self.assertEqual(patterns(1,238,36),[(2,)+(3,)*26])
        self.assertEqual(patterns(0,225,0),[(3,)*29,(3,)*28+(4,)])
        if DEST:
            audit(DEST)


DEST = None
if __name__=='__main__':
    if len(sys.argv)>1 and not sys.argv[1].startswith('-'):
        DEST = Path(sys.argv.pop(1))
    unittest.main()
