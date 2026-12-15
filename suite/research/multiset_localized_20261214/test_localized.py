"""Independent pointwise reconstruction, run only after both exports."""
import csv
import json
from collections import defaultdict
from itertools import combinations_with_replacement as pairs
from math import comb, prod
from pathlib import Path
import subprocess
import sys
import unittest

parent = Path('../multiset_indicators_20261214')
sys.path.insert(0,str(parent.resolve()))
from sites import zeros


def sites(t):
    blocks = defaultdict(list)
    lookup = {}
    for x,y,z in pairs(range(13),3):
        p = ((x+y+z)%13,(x*y+y*z+z*x)%13,x*y*z%13)
        assert p not in lookup
        lookup[p] = tuple(min(i//2,5) for i in (x,y,z))
    for _,p in zeros(t):
        blocks[lookup[p]].append(p)
    return blocks


def echelon(rows):
    a = [r[:] for r in rows]
    for k in range(len(a)):
        pivot = next((i for i in range(k,len(a)) if a[i][k]),None)
        if pivot is None:
            return None
        a[k],a[pivot] = a[pivot],a[k]
        inv = pow(a[k][k],-1,13)
        a[k] = [inv*x%13 for x in a[k]]
        for i,r in enumerate(a):
            if i!=k:
                a[i] = [(x-r[k]*y)%13 for x,y in zip(r,a[k])]
    return a


def monomials(pts):
    # Check every candidate in degree order, including multiples of rejected words.
    pivots = {}
    words = []
    columns = []
    for degree in range(len(pts)):
        for word in pairs(range(3),degree):
            v = [prod(p[j] for j in word)%13 for p in pts]
            y = v[:]
            for j,b in sorted(pivots.items()):
                y = [(x-y[j]*z)%13 for x,z in zip(y,b)]
            if any(y):
                j = next(i for i,x in enumerate(y) if x)
                pivots[j] = [x*pow(y[j],-1,13)%13 for x in y]
                columns.append(v)
                words.append(list(word))
                if len(words)==len(pts):
                    return words,columns
    assert not pts
    return [],[]


def read(path):
    with path.open() as stream:
        return list(csv.DictReader(stream))


def reconstruct(t,d,out):
    parts = sites(t)
    pts,columns,sizes = [],[],[]
    calls = 0
    n = d['n']
    assert len(d['blocks'])==len(out['words'])==56
    widths = [2]*5+[3]
    for key,b,expected in zip(pairs(range(6),3),d['blocks'],out['words'],strict=True):
        pts0 = parts[key]
        words,cols = monomials(pts0)
        size = prod(comb(widths[j]+key.count(j)-1,key.count(j)) for j in set(key))
        assert b==[*key,size,len(pts0),words] and expected==words
        sizes.append(len(pts0))
        if words:
            # Every candidate extension through the last retained word.
            calls += sum((len(w)+1,w+[j]) <= (len(words[-1]),words[-1])
                         for w in words for j in range(w[-1] if w else 0,3))
            # Each generator occurrence appears in d+2 other pairs and twice in its square.
            calls += (len(words)+4)*(3+sum(map(len,words)))
        for v in cols:
            columns.append([0]*len(pts)+v+[0]*(n-len(pts)-len(v)))
        pts.extend(pts0)
    assert len(pts)==len(columns)==n and sum(b[3] for b in d['blocks'])==455
    assert d['calls']==calls
    coords = [list(col) for col in zip(*pts)]
    eye = [[int(i==j) for j in range(n)] for i in range(n)]
    matrix = echelon([list(row)+e for row,e in zip(zip(*columns),eye)])
    inv = [r[n:] for r in matrix]
    def expand(y):
        return [sum(x*z for x,z in zip(row,y))%13 for row in inv]
    a = list(map(list,zip(*(expand(col) for col in [[1]*n]+coords))))
    assert a==d['affine']
    all_vars = coords+columns
    products = []
    for i,j in pairs(range(n+3),2):
        y = [x*z%13 for x,z in zip(all_vars[i],all_vars[j])]
        if any(y):
            products.append([[i,j],expand(y)])
    assert products==d['products']
    f = out['frame']
    assert f==d['wins'][0] and f==sorted(set(f)) and len(f)==4
    graph = [[1]*n]+coords+[v for i,v in enumerate(columns) if i not in f]
    assert len(graph)==n and echelon(graph) is not None
    support = 0
    for (i,j),row in zip(pairs(range(1,n),2),out['rules'],strict=True):
        assert [k for k,x in row]==sorted(set(k for k,x in row))
        assert all(0<=k<n and 0<x<13 for k,x in row)
        assert all((graph[i][h]*graph[j][h]-sum(x*graph[k][h] for k,x in row))%13==0
                   for h in range(n))
        support+=1+len(row)
    assert support==d['cost']
    data = [n,d['valid'],support,len(d['wins']),len(products)]
    for r in d['wins']+a:
        data.extend(r)
    for ij,v in products:
        data.extend(ij+v)
    return data,sizes


class LocalTests(unittest.TestCase):
    def test_localized(self):
        refs = read(parent/'costs.csv')
        old = read(Path('../multiset_rewrites_20261214/costs.csv'))
        records = []
        payload = []
        if DEST is None:
            for t in range(13):
                for pts in sites(t).values():
                    self.assertEqual(len(monomials(pts)[0]),len(pts))
            return
        local = [json.loads(s) for s in (DEST/'local.jsonl').read_text().splitlines()]
        rules = json.loads((DEST/'rules.json').read_text())
        for t,d,out,ref in zip(range(13),local,rules,refs,strict=True):
            assert t==d['t']==out['t']==int(ref['t'])
            data,sizes = reconstruct(t,d,out)
            payload.extend(data)
            n = d['n']
            assert n==int(ref['n']) and n*(n-1)//2==int(ref['m'])
            prev = [r for r in old if int(r['t'])==t]
            assert len(prev)==5
            for k in ('tree','two'):
                assert int(ref[k])==min(int(r[k]) for r in prev)
            assert int(ref['lower'])<=d['cost']
            records.append([t,n,n*(n-1)//2,sum(x>0 for x in sizes),sizes.count(1),
                            max(sizes),d['calls'],comb(n,4),d['valid'],len(d['wins']),
                            d['cost'],*[int(ref[k]) for k in ('direct','unrestricted','tree','two','lower')]])
        subprocess.run([DEST/'check'],input=' '.join(map(str,payload)),text=True,check=True)
        with (DEST/'costs.csv').open('w') as stream:
            w = csv.writer(stream,lineterminator='\n')
            w.writerow('t n m active singles largest calls subsets valid ties local indicators unrestricted tree two lower'.split())
            w.writerows(records)
        print('Totals',*[sum(c) for c in zip(*records)])


DEST = None
if __name__=='__main__':
    if len(sys.argv)>1 and not sys.argv[1].startswith('-'):
        DEST = Path(sys.argv.pop(1))
    unittest.main()
