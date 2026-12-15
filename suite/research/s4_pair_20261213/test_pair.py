"""Independent combinatorial, rank and matched size certificates."""
from collections import Counter
from itertools import combinations_with_replacement
from math import comb
from pathlib import Path
import csv
import lzma
import sys
import unittest

ROOT=Path(__file__).resolve().parent
BLOCKS=ROOT.parent/'s4_blocks_20261213'
AFFINE=ROOT.parent/'s4_affine_20261213'


def load(directory,name):
    with lzma.open(directory/(name+'.csv.xz'),'rt') as f:
        return list(csv.DictReader(f))


def structure():
    b=[tuple(map(int,s)) for s in (ROOT/'block.txt').read_text().split()]
    assert len(set(b))==len(b)==54 and b[0]==(0,0,0)
    assert all(len(x)==3 and sum(x)<=7 for x in b)
    assert [sum(x) for x in b]==sorted(sum(x) for x in b)
    assert all(sum(x)==1 for x in b[1:4])
    pairs={}
    edges=[]
    splits=set()
    for i,j in combinations_with_replacement(range(len(b)),2):
        e=tuple(a+c for a,c in zip(b[i],b[j]))
        k,l=pairs.setdefault(e,(i,j))
        if (k,l)!=(i,j):
            edges.append((i,j,k,l))
            assert i>0
            if k==0 and j<l:
                splits.add(l)
    assert splits==set(range(4,len(b)))
    assert len(pairs)==comb(17,3) and len(edges)==805
    assert (ROOT/'trials.txt').read_text().split()==[
        '54','0','success',':'.join((ROOT/'block.txt').read_text().split())]
    return edges


def inspect(path):
    with open(path) as f:
        assert next(f).split()==['B']+(ROOT/'block.txt').read_text().split()
        for edge in structure():
            assert next(f).split()==['C',*map(str,edge)]
        counts=Counter()
        for row in f:
            tag,ident,idx,s,terms=row.split(maxsplit=4)
            assert tag in ('G','Q')
            counts[tag,ident]+=1
    assert Counter(counts.values())==Counter({394:78,283:12})


def costs():
    records=load(ROOT,'results')
    assert len(records)==len({(x['mask'],x['t']) for x in records})==891
    a=load(AFFINE,'direct')
    mats=[x for x in load(AFFINE,'ranks') if x['policy']=='direct']
    old=load(BLOCKS,'results')
    dims=[]
    totals=Counter()
    for r,x,y,z in zip(records,a,mats,old,strict=True):
        assert all(p[k]==r[k] for k in ('mask','t') for p in (x,y,z))
        assert r['dim']==r['linear_rank']==x['dim']==z['dim']
        n=int(r['dim'])
        dims.append(n)
        assert int(y['width'])-int(y['rank'])==n
        assert int(r['trim_rank'])==3
        # Kernel dimension of the projected 283 selected multipliers.
        dependencies=n-int(r['trim_rank'])
        rank=805+394+283-dependencies
        assert rank+n==1485
        assert rank-(54-n)==1431
        totals['affine_rank']+=rank
        totals['parent_terms']+=2*626+int(z['grid_terms'])+int(z['quartic_terms'])
        totals['terms']+=2*805+int(r['grid_terms'])+int(r['quartic_terms'])
        totals['full_terms']+=2*805+int(r['grid_terms'])+int(r['quartic_terms'])*286//283
        totals['affine_products']+=int(x['setup_mul'])+int(x['mul'])
        totals['affine_eq']+=int(x['rows'])
        totals['affine_cells']+=int(y['width'])*int(y['rows'])
    assert (min(dims),max(dims))==(3,54)
    assert dims.count(3)==dims.count(54)==2
    for name,h,w in [('blocks',810*46,comb(48,3)),('full',1485,1485),('pair',1482,1485)]:
        totals[name+'_cells']=len(records)*h*w
    return totals


class PairTest(unittest.TestCase):
    def test_pair(self):
        self.assertEqual(len(structure()),805)
        self.assertEqual(comb(55,2)-3,1482)
        self.assertEqual(costs()['affine_eq'],16768)


if __name__=='__main__':
    if len(sys.argv)>1:
        inspect(sys.argv[1])
    print(costs())
