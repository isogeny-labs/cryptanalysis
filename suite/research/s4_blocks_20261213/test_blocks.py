"""Independent matrix certificates and comparison at the actual input dimensions."""
from collections import Counter, defaultdict
from itertools import combinations_with_replacement as multisets, product
from math import comb
from pathlib import Path
import csv
import lzma
import sys
import unittest
from cover import minimum

ROOT = Path(__file__).resolve().parent
PARENT = ROOT.parent/'s4_affine_20261213'


def add(a,b):
    return tuple(x+y for x,y in zip(a,b))


def through(d):
    return {x for x in product(range(d+1),repeat=3) if sum(x)<=d}


def block():
    return [tuple(map(int,x)) for x in (ROOT/'block.txt').read_text().split()]


def connected(b,edges):
    # Index each actual cubic column as a sorted triple, padding with slot 0.
    triples=list(multisets(range(len(b)),3))
    parent={x:x for x in triples}
    def root(x):
        while parent[x]!=x:
            parent[x]=parent[parent[x]]
            x=parent[x]
        return x
    for i,j,k,l in edges:
        assert i and add(b[i],b[j])==add(b[k],b[l])
        for a in range(len(b)):
            x=root(tuple(sorted((i,j,a))))
            y=root(tuple(sorted((k,l,a))))
            parent[x]=y
    components={}
    for triple in triples:
        i,j,k=triple
        e=add(b[i],add(b[j],b[k]))
        assert components.setdefault(e,root(triple))==root(triple)
    assert set(components)==through(18)
    return len(triples)-len(components)


def structure(path):
    b=block()
    edges=[]
    shifts=defaultdict(set)
    with open(path) as stream:
        header=next(stream).split()
        assert header[0]=='B' and b==[tuple(map(int,s)) for s in header[1:]]
        for row in stream:
            if row.startswith('C '):
                edges.append(tuple(map(int,row.split()[1:])))
            elif row.startswith('Q '):
                _,t,_,s,_=row.split(maxsplit=4)
                shifts[t].add(int(s))
    assert len(set(edges))==len(edges)==626
    assert len(set(b))==46 and set(b[:4])==through(1)
    assert {add(x,y) for x in b for y in b}==through(12)
    assert {l for i,j,k,l in edges if k==0 and i<l and j<l}==set(range(4,len(b)))
    assert connected(b,edges)==15966
    for p in through(18)-through(10):
        assert any(sum(p)-sum(x) in (11,12) and all(i<=j for i,j in zip(x,p)) for x in b)
    optimal,visits=minimum(b)
    assert len(optimal)==15 and shifts
    for s in shifts.values():
        assert set(optimal)==s
        assert through(10)<={add(b[i],y) for i in s for y in b}
    print('Verified triple components, triangular definitions and shifted covers',visits,file=sys.stderr)


def read(path):
    with lzma.open(path,'rt') as f:
        return list(csv.DictReader(f))


def costs():
    total=Counter()
    ranks=[r for r in read(PARENT/'ranks.csv.xz') if r['policy']=='direct']
    results=read(ROOT/'results.csv.xz')
    baseline=read(PARENT/'direct.csv.xz')
    assert len(results)==len({(r['mask'],r['t']) for r in results})==891
    for r,old,mat,initial in zip(results,baseline,ranks,read(ROOT/'initial.csv.xz'),strict=True):
        for k in ('mask','t','dim'):
            assert r[k]==old[k]==initial[k]
        assert (r['mask'],r['t'])==(mat['mask'],mat['t'])
        n=int(r['dim'])
        assert int(mat['rank'])+n==int(mat['width'])
        assert int(r['grid_terms'])<int(initial['grid_terms'])
        assert int(r['quartic_terms'])*16==int(initial['quartic_terms'])*15
        for name in ('mul','setup_mul','rows'):
            total[name]+=int(old[name])
        total['parent_cells']+=int(mat['width'])*int(mat['rows'])
        total['parent_rows']+=int(mat['rows'])
        total['parent_columns']+=int(mat['width'])
        total['terms']+=2*626+int(r['grid_terms'])+int(r['quartic_terms'])
        total['initial_terms']+=2*626+int(initial['grid_terms'])+int(initial['quartic_terms'])
        total['rank']+=15966+1044+(286-n)
        assert 15966+1044+(286-n)==comb(48,3)-n
    return total


class Certificate(unittest.TestCase):
    def test_blocks(self):
        b=block()
        self.assertEqual(len(b),46)
        self.assertEqual(len(minimum(b)[0]),15)
        self.assertEqual(comb(47,2)-455,626)
        self.assertLess(626+169+15,comb(46,2))
        self.assertEqual(costs()['rows'],16768)


if __name__=='__main__':
    if len(sys.argv)>1:
        structure(sys.argv[1])
    else:
        print(costs())
