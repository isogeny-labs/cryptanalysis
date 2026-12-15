"""Direct checks on the original triples. No quotient or packing imports."""
from collections import Counter, defaultdict
import csv
from itertools import combinations_with_replacement as words
import json
from math import comb
from pathlib import Path
import sys
from tempfile import TemporaryDirectory
import unittest

sys.path.insert(0,str(Path('../multiset_seven_cuts_20261214').resolve()))
from test_seven_cuts import N, evaluate, combine, packed, rank, sylvester, mul


def annihilators(rows,n):
    # Echelonize evaluation rows from the left and back-solve for
    # functionals on sites annihilating every polynomial through nine.
    piv = {}
    for row in rows:
        v = list(row)
        for i in range(n):
            a = v[i]%13
            if not a:
                continue
            if i not in piv:
                inv = pow(a,-1,13)
                piv[i] = [x*inv%13 for x in v]
                break
            for j in range(i+1,n):
                v[j] -= a*piv[i][j]
    assert len(piv)==195
    for free in sorted(set(range(n))-piv.keys()):
        v = [int(j==free) for j in range(n)]
        for i in sorted(piv,reverse=True):
            v[i] = -sum(x*y for x,y in zip(v,piv[i]))%13
        assert all(sum(x*y for x,y in zip(v,r))%13==0 for r in rows)
        yield v


def obstruction(fibers,points,pool):
    left,right = ({0,1,5,12},{4,8,10,11})
    domain = lambda group:set().union(*(fibers[t] for t in group))
    assert not domain(left)&domain(right)
    active = left|right
    assert sum(58-len(fibers[t]) for t in active)==18
    sites = sorted(domain(active))
    assert len(sites)==212
    indices = [points.index(p) for p in sites]
    rows = [bytes(v[i] for i in indices) for v in pool[:comb(12,3)]]
    checks = list(annihilators(rows,len(indices)))
    assert len(checks)==17
    parts = {p:{t for t in active if p in fibers[t]} for p in sites}
    weights = {p:col for p,col in zip(sites,zip(*checks))}

    def vectors(todo,sign,path=()):
        if not todo:
            yield bytes(sign*sum(col)%13 for col in zip(*path))
            return
        t = min(todo)
        for p in fibers[t]:
            if parts[p]<=todo:
                yield from vectors(todo-parts[p],sign,path+(weights[p],))

    a,b = list(vectors(left,1)),list(vectors(right,-1))
    assert (len(a),len(b))==(10909,7482)
    assert not set(a).intersection(b)


def audit(dest):
    data = json.loads((dest/'dictionary.json').read_text())
    triples = list(words(range(13),3))
    points = [((a+b+c)%13,(a*b+a*c+b*c)%13,a*b*c%13) for a,b,c in triples]
    assert len(set(points))==N
    fibers = [{p for s,p in zip(triples,points) if not sylvester(s,t)} for t in range(13)]
    union = set.union(*fibers)
    counts = Counter(p for t in (4,8,11) for p in fibers[t])
    assert all(len(fibers[t])==55 for t in (4,8,11))
    assert sum(v>=2 for v in counts.values())==58
    assert len(union)==295 and len(fibers[2])==26
    mons = [w for d in range(13) for w in words(range(3),d)]
    pool = [evaluate(u,list(zip(*points))) for u in mons]
    obstruction(fibers,points,pool)
    enc = list(map(packed,pool))
    classes = [[tuple(p) for p in c] for c in data['classes']]
    assert len(classes)==58 and all(classes)
    assert Counter(p for c in classes for p in c)==Counter(list(union))
    forms = dict(enumerate(data['forms'],1))
    assert len(forms)==57 and len(data['picks'])==len(data['decode'])==13
    vals = {}
    for key,v in forms.items():
        assert v[-1] and len(v)<=comb(14,3) and min(v)>=0 and max(v)<13
        vals[key] = combine(v,enc)
    domains = defaultdict(set)
    with (dest/'audit.csv').open('w') as f:
        out = csv.writer(f,lineterminator='\n')
        out.writerow('t n rows terms degree decode_terms'.split())
        for t,fiber in enumerate(fibers):
            n = len(fiber)
            decode = [tuple(p) for p in data['decode'][t]]
            selected = data['picks'][t]
            assert len(decode)==n and set(decode)==fiber
            assert len(selected)==n-1 and selected==sorted(set(selected))
            assert all(len(fiber.intersection(c))<=1 for c in classes)
            assert all(p in classes[k] for k,p in zip([0]+selected,decode))
            idx = [points.index(p) for p in decode]
            coords = []
            deg = 0
            for j,key in enumerate(selected,1):
                domains[key].update(idx)
                v = bytes(vals[key][i] for i in idx)
                assert v==bytes(j)+b'\1'+bytes(n-j-1)
                coords.append(v)
                deg = max(deg,len(mons[len(forms[key])-1]))
            for i,j in words(range(n-1),2):
                assert mul(coords[i],coords[j])==(coords[i] if i==j else bytes(n))
            inverse = [[row[0]]+[(x-row[0])%13 for x in row[1:]] for row in zip(*decode)]
            for j,p in enumerate(decode):
                assert tuple((r[0]+(r[j] if j else 0))%13 for r in inverse)==p
            out.writerow([t,n,comb(n,2),comb(n,2)+n-1,deg,
                          sum(x!=0 for r in inverse for x in r)])
    assert domains.keys()==forms.keys()
    blocks = defaultdict(list)
    for key,indices in domains.items():
        blocks[tuple(sorted(indices))].append(key)
    with (dest/'degrees.csv').open('w') as f:
        out = csv.writer(f,lineterminator='\n')
        out.writerow('key sites degree lower_rank terms'.split())
        for idx,keys in sorted(blocks.items(),key=lambda item:min(item[1])):
            def restrict(v):
                return bytes(v[i] for i in idx).ljust(N,b'\0')
            low = {}
            for key in sorted(keys):
                row = forms[key]
                d = len(mons[len(row)-1])
                if d not in low:
                    basis = [restrict(v) for v in pool[:comb(d+2,3)]]
                    low[d] = basis,rank(basis)
                basis,h = low[d]
                assert rank(basis+[restrict(vals[key])])==h+1
                out.writerow([key,len(idx),d,h,len(row)-row.count(0)])
    print('degrees',Counter(len(mons[len(v)-1]) for v in forms.values()))


class DictionaryTests(unittest.TestCase):
    def test_dictionary(self):
        with TemporaryDirectory() as tmp:
            dest = Path(tmp)
            (dest/'dictionary.json').write_bytes(Path('dictionary.json').read_bytes())
            audit(dest)
            for name in ('audit.csv','degrees.csv'):
                self.assertEqual((dest/name).read_bytes(),Path(name).read_bytes())


if __name__=='__main__':
    if len(sys.argv)==2 and Path(sys.argv[1]).is_dir():
        audit(Path(sys.argv[1]))
    else:
        unittest.main()
