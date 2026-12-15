"""Fixed linear section for the mixed pair presentation, independent of grid and parameter."""
from itertools import combinations_with_replacement
from pathlib import Path
import sys

import numpy as np


def layer(d):
    return [(i,j,d-i-j) for i in range(d+1) for j in range(d-i+1)]


MON = [e for d in range(17) for e in layer(d)]
IDX = {e:i for i,e in enumerate(MON)}
PAIRS = list(combinations_with_replacement(range(57),2))


def slots():
    terms = []
    for line in Path('block.txt').read_text().splitlines():
        p = {}
        for term in line.split():
            xyz,c = term.split(':')
            e = tuple(map(int,xyz))
            assert len(e)==3 and sum(e)<=8 and 0<int(c)<13 and e not in p
            p[e] = int(c)
        terms.append(p)
    assert len(terms)==57
    return terms


def expansion():
    p = slots()
    a = np.zeros((1653,969),dtype=np.int16)
    count = 0
    for k,(i,j) in enumerate(PAIRS):
        for x,c in p[i].items():
            for y,d in p[j].items():
                z = tuple(a+b for a,b in zip(x,y))
                a[k,IDX[z]] += c*d
                count += 1
    return a%13,count


def make(directory):
    a,terms = expansion()
    work = np.hstack((a.T,np.eye(969,dtype=np.int16)))
    basis = []
    mul = add = terms
    inv = 0
    for j in range(1653):
        i = len(basis)
        r = np.flatnonzero(work[i:,j])
        if not len(r):
            continue
        k = i+r[0]
        work[[i,k]] = work[[k,i]]
        if work[i,j]!=1:
            work[i] = work[i]*pow(int(work[i,j]),-1,13)%13
            inv += 1
            mul += work.shape[1]
        ids = np.flatnonzero(work[:,j])
        ids = ids[ids!=i]
        work[ids] = (work[ids]-work[ids,j,None]*work[i])%13
        mul += len(ids)*work.shape[1]
        add += len(ids)*work.shape[1]
        basis.append(j)
        if len(basis)==969:
            break
    assert len(basis)==969 and basis[:57]==list(range(57))
    rest = sorted(set(range(1653))-set(basis))
    # work = [L^{-T} A^T | L^{-T}] where L consists of the selected rows.
    kernel = np.zeros((684,1653),dtype=np.int8)
    kernel[range(684),rest] = 1
    kernel[:,basis] = (-work[:,rest].T)%13
    np.save(directory/'basis.npy',np.array(basis,dtype='<u2'))
    np.save(directory/'kernel.npy',kernel)
    np.save(directory/'section.npy',work[:,1653:].T.astype(np.uint8))
    print('template',mul,add,inv)


def read_rows(path):
    groups = {}
    with open(path) as f:
        for line in f:
            tag,key,g,s,*tail = line.split()
            row = np.zeros(969,dtype=np.int32)
            for term in tail:
                i,c = map(int,term.split(','))
                assert 0<c<13 and row[i]==0
                row[i] = c
            record = groups.setdefault((tag,int(key)),{})
            assert (int(g),int(s)) not in record
            record[int(g),int(s)] = row
    return groups


def select(groups,mask,t):
    from math import comb
    w=mask.bit_count()
    skip={v[0]:v[2:] for v in (list(map(int,line.split())) for line in
          Path('omit.txt').read_text().splitlines())}[w]
    assert len(set(skip))==10 and all(comb(w+1,3)<=i<comb(w+2,3) for i in skip)
    keys=[i for i in range(comb(w+2,3)) if i not in skip]
    return np.stack([*groups['G',mask].values(),*[groups['Q',t][0,i] for i in keys]])


def lift(plain,basis,section,kernel):
    assert plain.shape==(959,969)
    out=np.zeros((1643,1653),dtype=np.uint8)
    out[:684]=kernel
    out[684:,basis]=((plain.astype(float) @ section.astype(float))%13).astype(np.uint8)
    # A fixed consistency row gives every lifted row a nonbasis quadratic term.
    out[684:]=(out[684:]+kernel[0])%13
    return out


def materialize(directory,mask,t,path):
    groups = read_rows(directory/'rows')
    plain = select(groups,mask,t)
    out=lift(plain,*(np.load(directory/(name+'.npy')) for name in ('basis','section','kernel')))
    with path.open('xb') as f:
        np.save(f,out)


if __name__=='__main__':
    if len(sys.argv)==2:
        make(Path(sys.argv[1]))
    else:
        materialize(Path(sys.argv[1]),int(sys.argv[2]),int(sys.argv[3]),Path(sys.argv[4]))
