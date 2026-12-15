"""External verification only. Point data never enter main.rs."""
import csv
import itertools
import lzma
import sys
from pathlib import Path

import numpy as np


def points(mask, t):
    roots = [i for i in range(13) if mask >> i & 1]
    found = []
    for x, y, z in itertools.combinations_with_replacement(roots, 3):
        def q(a, b):
            return (a-b)**2, -2*(a+b)*(a*b+1)-4, (a*b-1)**2-4*(a+b)
        a, b, c = q(x, y)
        d, e, f = q(z, t)
        if ((a*f-c*d)**2-(a*e-b*d)*(b*f-c*e)) % 13 == 0:
            found.append([(x+y+z)%13, (x*y+x*z+y*z)%13, (x*y*z)%13])
    return found


def full(a):
    a = a.copy()
    for i in range(len(a)):
        j = next(j for j in range(i, len(a)) if a[j, i])
        a[[i, j]] = a[[j, i]]
        a[i] = a[i] * pow(int(a[i, i]), -1, 13) % 13
        a[i+1:] = (a[i+1:] - a[i+1:, i:i+1]*a[i]) % 13


def totals(rows):
    def amount(row, name):
        return tuple(sum(int(row[p+'_'+op]) for p in name.split())
                     for op in ('mul', 'add', 'inv'))
    for name in ('compact', 'literal', 'setup', 'cubic', 'setup cubic'):
        costs = [amount(row, name) for row in rows]
        print(name, *map(sum, zip(*costs)))
        delta = [amount(r,'compact')[0]-c[0] for r,c in zip(rows,costs)]
        print('wins ties losses', sum(d<0 for d in delta), delta.count(0),
              sum(d>0 for d in delta), 'max delta', max(delta), 'at',
              [(r['mask'],r['t']) for d,r in zip(delta,rows) if d==max(delta)][:3])
    print('low', sum(int(r['low_mul']) for r in rows))
    from collections import Counter
    print('shift rounds', sorted(Counter(r['profile'].count(':') for r in rows).items()))


def read_rows(stream, pairs):
    lookup = {tuple(pair): i for i,pair in enumerate(pairs)}
    groups = {}
    with open(stream) as f:
        assert next(f).split()[1:] == Path('../s4_pair_20261213/block.txt').read_text().split()
        for line in f:
            tag, *args = line.split()
            row = np.zeros(1485, dtype=np.int32)
            if tag=='C':
                i,j,k,l = map(int,args)
                row[lookup[i,j]],row[lookup[k,l]] = 1,-1
                key = 'C',0
            else:
                key = tag,int(args[0])
                for term in args[3:]:
                    c,i,j = map(int,term.split(','))
                    row[lookup[i,j]] += c
            groups.setdefault(key,[]).append(row)
    return {key: np.stack(group) for key,group in groups.items()}


def verify(forms, rows, stream):
    block = np.array([list(map(int,s)) for s in Path('../s4_pair_20261213/block.txt').read_text().split()])
    pairs = np.frombuffer(forms.read(2970), dtype=np.uint8).reshape(1485, 2)
    assert sorted(map(tuple,pairs)) == list(itertools.combinations_with_replacement(range(54),2))
    matrices = read_rows(stream, pairs)
    cases = Path('../s4_symbolic_20261213/cases.csv').read_text().splitlines()
    assert len(rows)==len(cases)==891
    with lzma.open('../s4_affine_20261213/direct.csv.xz','rt') as f:
        baseline = list(csv.DictReader(f))
    for row,case,old in zip(rows,cases,baseline,strict=True):
        assert row['mask']+','+row['t']==case==old['mask']+','+old['t']
        for op in ('mul','add','inv'):
            assert int(row['setup_'+op])==int(old['setup_'+op])+int(old[op])
        pts = np.array(points(*map(int,case.split(','))),dtype=np.int64)
        n = forms.read(1)[0]
        assert len(pts)==n==int(row['n'])==int(old['dim'])
        free = np.frombuffer(forms.read(2*n),dtype='<u2')
        nf = np.frombuffer(forms.read(1485*n),dtype=np.uint8).reshape(1485,n)
        assert nf.max()<13 and np.array_equal(nf[free],np.eye(n))
        mask,t = map(int,case.split(','))
        for key,size in [(('C',0),805),(('G',mask),394),(('Q',t),283)]:
            assert matrices[key].shape==(size,1485)
            assert not ((matrices[key] @ nf.astype(np.int32)) % 13).any()
        slots = ((pts[:,None,:]**block[None,:,:])%13).prod(axis=2)%13
        values = slots[:,pairs[:,0]]*slots[:,pairs[:,1]]%13
        full(values[:,free])
        assert np.array_equal(values[:,free] @ nf.T % 13, values)
    assert forms.read()==b''


if __name__=='__main__':
    with open(sys.argv[1]) as f:
        data = list(csv.DictReader(f))
    with open(sys.argv[2],'rb') as f:
        verify(f, data, sys.argv[3])
    totals(data)
