"""Independent site, alternating-product and highest-part checks."""
import csv
from itertools import combinations_with_replacement as words
import json
from math import comb
from pathlib import Path
import sys
import unittest

prev = Path('../multiset_seven_cuts_20261214')
sys.path.insert(0,str(prev.resolve()))
from test_seven_cuts import H,N,ambient,chunks,combine,draw,mul,packed,rank,read,sylvester


def exact_rank(rows):
    # Reverse homogeneous pivots, delaying reductions until each pivot.
    pivots = {}
    for row in rows:
        v = list(row)
        for i in range(len(v)-1,-1,-1):
            a = v[i]%13
            if not a:
                continue
            if i not in pivots:
                inv = pow(a,-1,13)
                pivots[i] = [(x*inv)%13 for x in v[:i]]
                break
            for j,x in enumerate(pivots[i]):
                v[j] += (13-a)*x
    return len(pivots)


def homogeneous(polys,d):
    index = {w:i for i,w in enumerate(words(range(7),d))}
    for poly in polys:
        lead = max(map(len,poly))
        if lead>d:
            continue
        top = [(w,c) for w,c in poly.items() if len(w)==lead]
        for multiplier in words(range(7),d-lead):
            row = bytearray(len(index))
            for w,c in top:
                row[index[tuple(sorted(w+multiplier))]] = c%13
            yield row


def polynomial(basis,coefficients):
    return {tuple(w):c for w,c in zip(basis,coefficients) if c}


def block(vectors,cap,basis):
    return rank(mul(v,w) for v,d in vectors for w in basis[:H[cap-d]])


def patterns(b,m):
    # Complete enumeration of degree multisets through the first viable count.
    for k in range(1,13):
        valid = []
        for deg in words(range(2,6),k):
            a = deg.count(2)
            if a>b:
                continue  # a dependent quadratic would contradict minimality
            bound = sum(H[5-e] for e in deg)-8*comb(a,2)
            if bound>=m:
                valid.append(deg)
        if valid:
            return valid
    raise AssertionError('no pattern')


def audit(dest):
    sites = list(words(range(13),3))
    basis,values,mono = ambient(dest,sites)
    graph = json.loads((dest/'common.json').read_text())
    B = graph['basis']
    common = []
    for head,tail in graph['rules']:
        p = polynomial(B,tail)
        p[tuple(head)] = -1
        common.append(p)
    assert [exact_rank(homogeneous(common,d)) for d in [4,5]]==[46,287]
    old = json.loads((prev/'equations.json').read_text())
    primary = json.loads((dest/'equations.json').read_text())
    alternatives = {r['t']:r for r in json.loads((dest/'alternatives.json').read_text())}
    mixed = {int(r['t']):r for r in read(dest/'mixed.csv')}
    assert set(mixed)==set(alternatives)==set(range(13))-{7}
    flags = chunks(dest/'flag.bin')
    trace = iter(read(dest/'search.csv'))
    raw = chunks(dest/'quartics.bin',35)
    with (dest/'audit.csv').open('w') as f:
        writer = csv.writer(f,lineterminator='\n')
        writer.writerow('t variant image b affine old_rows old_terms old_at5 old_at6 count terms top4 top5'.split())
        for t,meta,prior,first in zip(range(13),read(dest/'results.csv'),old,primary,strict=True):
            target = bytes(sylvester(p,t) for p in sites)
            q = next(raw)
            assert combine(q,mono)==target
            m = N-target.count(0)
            assert first['t']==prior['t']==int(meta['t'])==t
            assert first['normal']==prior['normal'] and combine(first['normal'],values)==target
            dims = [h-rank(bytes(x if y==0 else 0 for x,y in zip(v,target))
                           for v in basis[:h]) for h in H[1:4]]
            linear,b,c = dims
            assert linear==0
            low = []
            for i in range(c):
                a,h = next(flags),next(flags)
                assert not any(a[36 if i<b else 116:])
                assert combine(a,values)==mul(target,combine(h,values))
                low.append(a)
            assert rank(low)==c
            aff = rank(mul(combine(a,values),u) for a in low[:b] for u in basis[:8])
            assert aff==8*b
            candidates = patterns(b,m)
            prior_vectors = [(combine(a,values),2 if len(a)<=36 else 3) for a in prior['cuts']]
            old5 = block(prior_vectors,5,basis)
            old6 = block(prior_vectors,6,basis)
            assert old5<m==old6
            configs = [('primary',meta,first)]
            if t in mixed:
                configs.append(('mixed',mixed[t],alternatives[t]))
            found = []
            for name,info,eq in configs:
                assert list(map(int,list(info.values())[:5]))==[t,m,b,c,aff]
                count,nq,trial,terms = map(int,list(info.values())[5:])
                fixed = eq.get('elementary_quartic',[])
                assert not fixed or bytes(fixed)==q
                assert trial==1 and count==len(eq['cuts'])
                gen = draw(t+1)
                coeffs = list(map(packed,low))
                vectors = []
                polys = []
                for j,a in enumerate(eq['cuts']):
                    direction = bytes(next(gen) for _ in range(b if j<nq else c))
                    assert combine(direction,coeffs).rstrip(b'\0')==bytes(a)
                    d = 2 if j<nq else 3
                    assert H[d-1]<len(a)<=H[d] and a[-1]
                    vectors.append((combine(a,values),d))
                    polys.append(polynomial(B,a))
                assert terms==sum(bool(x) for a in eq['cuts'] for x in a)
                if fixed:
                    assert any(q[20:])
                    vectors.append((target,4))
                    polys.append(polynomial([w for d in range(5) for w in words(range(3),d)],q))
                    terms += len(q)-q.count(0)
                found.append(tuple(d for _,d in vectors))
                assert block(vectors,5,basis)==m
                assert list(map(int,next(trace).values()))==[t,count,trial,nq,m]
                top4,top5 = (exact_rank(homogeneous(common+polys,d)) for d in (4,5))
                assert top4<210 and top5==462
                writer.writerow([t,name,m,b,aff,len(prior_vectors),sum(bool(x) for a in prior['cuts'] for x in a),
                                 old5,old6,len(polys),terms,top4,top5])
            assert sorted(found)==candidates
            print('verified',t,found,flush=True)
    assert all(next(it,None) is None for it in (raw,flags,trace))


class FiveTests(unittest.TestCase):
    def test_seven_five(self):
        self.assertEqual(patterns(10,429),[(2,)*5,(2,)*4+(3,)])
        self.assertEqual(patterns(1,413),[(2,)+(3,)*9])
        self.assertEqual(patterns(0,398),[(3,)*12,(3,)*11+(4,)])
        if DEST:
            audit(DEST)


DEST = None
if __name__=='__main__':
    if len(sys.argv)>1 and not sys.argv[1].startswith('-'):
        DEST = Path(sys.argv.pop(1))
    unittest.main()
