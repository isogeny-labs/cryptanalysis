"""Verify ordered evaluation and all uncompressed threshold certificates."""
import csv
from itertools import combinations_with_replacement
import json
from pathlib import Path
import subprocess
import sys
import unittest

import solve
from test_frontier import quadratic, zeros

def read(path):
    with path.open() as stream:
        return list(csv.DictReader(stream))


def check(dest):
    plans = json.loads((dest/'rules.json').read_text())
    old = read(solve.parent/'costs.csv')
    costs = read(dest/'costs.csv')
    sites = [[x for _,x in zeros(t)] for t in range(13)]
    expected = {(k,t) for k in ('6','8','deg22','deg23','linear') for t in range(13)}
    tested = 0
    for system,ref,price,r in zip(plans,old,costs,solve.basis.inputs(dest),strict=True):
        plan,t = system['plan'],system['t']
        expected.remove((plan,t))
        assert ref['plan']==price['plan']==r['index']==plan
        assert int(ref['t'])==int(price['t'])==r['t']==t
        n = len(sites[t])
        a,_,_,m,_,nnz = quadratic(r,sites[t],r['p'])
        assert a+4==n and int(ref['old'])==int(price['original'])==nnz+m
        assert int(ref['new'])==int(price['sparse'])
        assert [x for x,_ in r['rows']]==list(combinations_with_replacement(range(n-1),2))
        cols = [v for _,v in r['rows']]
        classes = set()
        for v in cols:
            lead = next(x for x in reversed(v) if x)
            classes.add(bytes(x*pow(lead,-1,13)%13 for x in v))
        assert [n,m,len(classes)]==[int(price[k]) for k in ('n','m','classes')]
        numbers = [n]+[c for v in cols for c in v]
        zero = [0]*n
        for mode in ('tree','two'):
            depth = {-1:0}
            total = 0
            assert len(system[mode])==m
            for i,j,c,terms in system[mode]:
                assert 0<=i<m and -1<=j<m and i!=j
                assert (j==-1 and c==0) or (j>=0 and 0<c<13)
                prev = zero if j==-1 else cols[j]
                if mode=='tree':
                    assert i not in depth and j in depth
                    depth[i] = depth[j]+1
                # Compare the whole affine expansion, including the constant.
                rhs = [(x-c*y)%13 for x,y in zip(cols[i],prev)]
                assert terms==[[k,x] for k,x in enumerate(rhs) if x]
                w = 1+int(j!=-1)+len(terms)
                numbers.extend([i,j if j!=-1 else m,c,w])
                total += w
            assert total==int(price[mode])
            if mode=='tree':
                assert max(depth.values())==int(price['depth'])
        assert int(price['tree'])-int(price['two'])==int(price['gap'])>=0
        output = subprocess.check_output([str(dest/'audit')],input=' '.join(map(str,numbers)),text=True)
        cycles,count = map(int,output.split())
        assert cycles==int(price['cycles']) and count==m+12*m*(m-1)//2
        tested += count
    assert not expected
    print('verified',len(plans),'systems and',tested,'candidates per class')


class RewriteTests(unittest.TestCase):
    def test_rewrites(self):
        links = solve.Links()
        self.assertTrue(links.add(0,1,2))
        self.assertTrue(links.add(1,2,3))
        self.assertFalse(links.add(0,2,6))
        self.assertTrue(links.add(0,2,7))
        self.assertFalse(links.add(1,-1,0))
        self.assertEqual(links.cycles,1)


if __name__=='__main__':
    if len(sys.argv)>1 and not sys.argv[1].startswith('-'):
        check(Path(sys.argv.pop(1)))
    unittest.main()
