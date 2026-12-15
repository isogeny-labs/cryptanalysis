"""Reconstruct coordinate projections by dense multiplication and group by raw slices."""
from itertools import combinations_with_replacement as multisets, product
from math import comb
from pathlib import Path
import sys
import numpy as np
from receipts import P,stats
from comparison import compare

sys.path.insert(0,str(P))
import runpy
verifier=runpy.run_path(str(P/"verify.py"))
partition,expansion,H,sweep,read,nnz=(verifier[k] for k in "partition expansion H sweep read nnz".split())


def reconstruct(path,mask):
    groups=partition(mask)
    pieces=[]
    with path.open('rb') as stream:
        stream.read(mask.bit_count())
        for labels in multisets(range(len(groups)),3):
            d=1
            for k,g in enumerate(groups):
                mult=labels.count(k)
                d*=comb(len(g)+mult-1,mult)
            n=stream.read(1)[0]
            stream.read(d*d)
            nf=np.frombuffer(stream.read(d*n),dtype=np.uint8).reshape(d,n)
            if not n:continue
            actions=np.frombuffer(stream.read(3*n*n),dtype=np.uint8).astype(np.int64).reshape(3,n,n)
            # Apply all three coordinates by increasing variable index, independent
            # of the first-positive predecessor used by the constructor.
            powers={}
            for e in product(range(17),repeat=3):
                if sum(e)>16:continue
                if sum(e)==0:
                    powers[e]=nf[-1].astype(np.int64)
                else:
                    k=max(i for i,x in enumerate(e) if x)
                    t=list(e)
                    t[k]-=1
                    powers[e]=powers[tuple(t)]@actions[k]%13
            pieces.append(powers)
        assert not stream.read()
    return {e:np.concatenate([p[e] for p in pieces]) for e in pieces[0]} if pieces else {}


def recount(inputs,inv):
    # Distinct raw restrictions give exactly the dictionary sizes. No child identifiers.
    n=len(inv)
    k=len(inputs)
    def interval(lo,hi):
        unique=np.unique(inputs[:,lo:hi],axis=0)
        size=len(unique)
        payload=2*k+n*size
        current=payload+6*size
        if hi==lo+1:
            mul=nnz(unique>1)*nnz(inv[lo]>1)
            return mul,0,size,current,payload,size
        mid=(lo+hi)//2
        m1,a1,u1,p1,l1,_=interval(lo,mid)
        m2,a2,u2,p2,l2,_=interval(mid,hi)
        x=unique[:,:mid-lo]@inv[lo:mid]%13
        y=unique[:,mid-lo:]@inv[mid:hi]%13
        add=nnz((x!=0)&(y!=0))
        peak=max(p1,l1+p2,l1+l2+current)
        return m1+m2,a1+a2+add,u1+u2+size,peak,payload,size
    return interval(0,n)


def check(path,block):
    mask,t=map(int,path.stem.split('-'))
    old=path.parent/'old'/path.stem
    for ext in ('.cert','.table'):
        assert old.with_suffix(ext).read_bytes()==path.with_suffix(ext).read_bytes()
    n,usage,costs=stats(path)
    dim,parent=read(old.parent,mask,t)
    assert n==dim
    parent.pop('emit')
    project=costs.pop('project')
    emit=costs.pop('emit')
    assert costs==parent
    if n<=1:
        assert not any(usage+list(project)+list(emit))
        return (0,0,0,0)
    power=reconstruct(path.with_suffix('.cert'),mask)
    slots=np.array([sum(x*power[e] for e,x in p.items())%13 for p in block])
    chosen,inv,_=sweep(slots,n,True)
    assert np.array_equal(slots[chosen]@inv%13,np.eye(n))
    # Independently expand into monomials, keeping the source accumulation order.
    def terms(i,j):
        for a,x in sorted(block[i].items()):
            for b,y in sorted(block[j].items()):
                yield tuple(u+v for u,v in zip(a,b)),x,y
    rows=[list(terms(i,j)) for i,j in multisets(chosen[1:],2)]
    keys=sorted({e for row in rows for e,x,y in row})
    inputs=np.array([power[e] for e in keys])
    mul,add,size,peak,live,roots=recount(inputs,inv)
    assert project==(mul,add,0),(path,project,mul,add)
    assert usage==[len(keys),sum(map(len,rows)),roots,size,(2*n-1)*len(keys),roots,peak,live]
    projected=dict(zip(keys,inputs@inv%13))
    out=np.fromfile(path,dtype=np.uint8).reshape(1653,57)
    mul=0
    add=int(n==56)
    itr=iter(rows)
    for r,(i,j) in enumerate(multisets(range(1,57),2),57):
        if j>=n:continue
        result=np.zeros(n,dtype=np.int64)
        for e,x,y in next(itr):
            mul+=int(x>1 and y>1)
            a=x*y%13
            v=projected[e]
            if a>1:mul+=nnz(v>1)
            add+=nnz((result!=0)&(v!=0))
            result=(result+a*v)%13
        assert np.array_equal(result,out[r,:n])
    assert emit==(mul,add,0),(path,emit,mul,add)
    return compare(rows,power,inv,inputs,emit,n)


if __name__=='__main__':
    block,_=expansion(H/'block.txt')
    paths=sorted(Path(sys.argv[1]).glob('*.table'))
    assert len(paths)==47
    with (Path(sys.argv[1])/"comparison.csv").open("w") as f:
        print("mask,t,copy_mul,copy_add,distinct_mul,distinct_add",file=f)
        for path in paths:
            m,t=map(int,path.stem.split("-"))
            values=check(path,block)
            if m==2**m.bit_count()-1 and t in (0,1,7):
                print(m,t,*values,sep=",",file=f)
    print('Verified all 47 byte streams, local certificates, costs and logical payloads.')
