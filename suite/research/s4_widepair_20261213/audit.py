"""Independent finite audit. All evaluation data stay here."""
import csv
from itertools import combinations_with_replacement
from math import comb
from pathlib import Path
import sys

import numpy as np

from lift import MON, PAIRS, slots, read_rows, select, lift
from mixed import rank

def mul(a,b):
    # Exact integral dot products: 1653 * 12^2 < 2^53.
    return (a.astype(np.float64) @ b.astype(np.float64)).astype(np.int64)%13

def layout(path):
    p=slots()
    assert p[:4]==[{e:1} for e in MON[:4]]
    assert [len(f) for f in p]==[1]*23+[8]*34
    # Show each term of each definition is a product of two earlier slots.
    available=[]
    for i,f in enumerate(p):
        if i>=4:
            assert set(f)<={tuple(x+y for x,y in zip(a,b))
                            for a,b in combinations_with_replacement(available,2)}
        if len(f)==1:
            e,c=next(iter(f.items()))
            assert c==1
            available.append(e)
    # Independent coefficient convolution by shifted index arrays.
    ix=np.full((17,17,17),-1)
    ix[tuple(np.array(MON).T)]=np.arange(969)
    slot=np.zeros((57,969),dtype=np.int32)
    for i,f in enumerate(p):
        for e,c in f.items():
            slot[i,ix[e]]=c
    a=np.zeros((1653,969),dtype=np.int32)
    for k,(i,j) in enumerate(PAIRS):
        for e,c in p[i].items():
            dest=ix[tuple((np.array(MON[:165])+e).T)]
            a[k,dest]+=c*slot[j,:165]
    a%=13
    basis=np.load(path/'basis.npy')
    section=np.load(path/'section.npy')
    kernel=np.load(path/'kernel.npy')
    rest=sorted(set(range(1653))-set(basis))
    assert len(rest)==684 and np.array_equal(basis[:57],np.arange(57))
    assert np.array_equal(kernel[:,rest],np.eye(684))
    assert not mul(kernel,a).any()
    assert np.array_equal(mul(section,a[basis]),np.eye(969))
    return a,basis,section,kernel

def grid(mask):
    xyz=list(combinations_with_replacement([x for x in range(13) if mask>>x&1],3))
    pts=np.array([((x+y+z)%13,(x*y+x*z+y*z)%13,x*y*z%13) for x,y,z in xyz],dtype=np.int64)
    assert len(set(map(tuple,pts)))==len(xyz)
    v=((pts[:,None,:]**np.array(MON)[None,:,:])%13).prod(axis=2)%13
    assert rank(v[:,:len(xyz)])==len(xyz)
    return xyz,v

def resultant(x,y,z,t):
    def quad(x,y):
        return (x-y)**2,-2*(x+y)*(x*y+1)-4,(x*y-1)**2-4*(x+y)
    a,b,c=quad(x,y)
    d,e,f=quad(z,t)
    return ((a*f-c*d)**2-(a*e-b*d)*(b*f-c*e))%13

def check(directory):
    a,basis,section,kernel=layout(directory)
    groups=read_rows(directory/'rows')
    assert len(groups)==27
    with open(directory/'results.csv') as f:
        stats=list(csv.DictReader(f))
    assert len(stats)==182
    print('mask,t,n,grid_rows,quartic_rows,affine_rank,head_rank,pair_columns,raw_terms')
    with open(directory/'forms','rb') as forms:
        for mask in range(8192):
            w=mask.bit_count()
            if w<12:continue
            xyz,v=grid(mask)
            g=groups['G',mask]
            gm=np.stack(list(g.values()))
            assert len(gm)==969-len(xyz) and not mul(gm,v.T).any()
            # Top blocks prove independence without using the reducer.
            for d in range(w,17):
                layer=np.stack([r for (_,s),r in g.items() if sum(MON[s])==d-w])
                lo,hi=comb(d+2,3),comb(d+3,3)
                assert len(layer)==hi-lo and not layer[:,hi:].any()
                assert rank(layer[:,lo:hi])==hi-lo
            for t in range(13):
                q=groups['Q',t]
                assert sorted(q)==[(0,i) for i in range(455)]
                qm=np.stack([q[0,i] for i in range(455)])
                vals=np.array([resultant(*p,t) for p in xyz])
                assert np.array_equal(mul(qm,v.T),v[:,:455].T*vals%13)
                roots=v[vals==0]
                n=len(roots)
                assert n==forms.read(1)[0]
                rec=stats.pop(0)
                assert [int(rec[k]) for k in ('width','mask','t','n')]==[w,mask,t,n]
                free=np.frombuffer(forms.read(2*n),dtype='<u2')
                def matrix(rows):
                    return np.frombuffer(forms.read(rows*n),dtype=np.uint8).reshape(rows,n)
                nf,pairs=matrix(969),matrix(1653)
                assert (nf<13).all() and (pairs<13).all()
                assert (free<len(xyz)).all() and np.array_equal(nf[free],np.eye(n))
                assert rank(roots[:,free])==n
                assert np.array_equal(mul(roots[:,free],nf.T),roots)
                assert np.array_equal(mul(a,nf),pairs)
                assert np.array_equal(mul(section,pairs[basis]),nf)
                assert not mul(kernel,pairs).any()
                assert not mul(gm,nf).any() and not mul(qm,nf).any()
                # The full grid evaluation map kills exactly the independent G rows.
                # Q products have rank grid_size - n by invertibility on P_(w-1).
                selected=select(groups,mask,t)
                # Direct rank of retained quartic products in the grid algebra.
                retained=selected[len(gm):]
                assert rank(mul(retained,v.T))==len(xyz)-n
                explicit=lift(selected,basis,section,kernel)
                assert (explicit[:,57:]!=0).any(axis=1).all()
                assert not mul(explicit,pairs).any()
                # Check every coefficient in the selected ordinary basis.
                assert np.array_equal(mul(explicit[684:],a),selected)
                affine=684+len(gm)+len(xyz)-n
                linear=rank(pairs[:57])
                heads=affine-(57-linear)
                assert linear==n and heads==1596 and affine==1653-n
                print(mask,t,n,len(gm),len(retained),affine,heads,len(pairs),
                      np.count_nonzero(selected),sep=',')
        assert not forms.read() and not stats

if __name__=='__main__':
    check(Path(sys.argv[1]))
