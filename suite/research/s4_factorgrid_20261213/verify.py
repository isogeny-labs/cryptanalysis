"""Local function checks and independent coefficient and charge reconstruction."""
from itertools import product, permutations, combinations_with_replacement as multisets
from pathlib import Path
import sys
import numpy as np
from panel import read

sys.path.insert(0,'../s4_powergrid_20261213')
from check import expansion, grid, rank, resultant, mul, table, H, i, j
from recount import formation, pairs, sweep, nnz


def partition(mask):
    nodes=[x for x in range(13) if mask>>x&1]
    groups=[nodes[k:k+2] for k in range(0,len(nodes),2)]
    if len(groups)>1 and len(groups[-1])==1:
        tail=groups.pop()
        groups[-1]+=tail
    return groups


def tensor(h,reps,p,ids=None):
    # Process all inputs simultaneously, ordered lexicographically by exponent.
    w=tuple(map(len,h))
    shape=tuple(np.maximum(w,np.add(p.shape,np.max(reps,axis=0))))
    a=np.zeros((*shape,len(reps)),dtype=np.int64)
    for k,e in enumerate(reps):
        a[tuple(map(slice,e,np.add(e,p.shape)))+(k,)]=p
    work=0
    for e in product(*(range(k-1,-1,-1) for k in shape)):
        if all(x<y for x,y in zip(e,w)):continue
        v=a[e]
        count=nnz(v)
        if not count:continue
        k=next(k for k in range(3) if e[k]>=w[k])
        for b in np.flatnonzero(h[k]):
            u=list(e)
            u[k]+=b-w[k]
            dest=a[tuple(u)]
            dest[:]=(dest-v*h[k][b])%13
            work+=count
    if ids is None:
        return a[tuple(map(slice,w))+(0,)],(work,work,0)
    out=np.zeros((len(reps),len(set(ids.values()))),dtype=np.int64)
    adds=work
    for e,k in ids.items():
        out[:,k]+=a[e]
        adds+=nnz(a[e])
    return out%13,(work,adds,0)


def local(label,groups,factors,t,q,stream,cost):
    h=[factors[k] for k in label]
    stabilizer=[s for s in permutations(range(3)) if tuple(label[k] for k in s)==label]
    def canonical(e):return min(tuple(e[k] for k in s) for s in stabilizer)
    exps=list(product(*(range(len(u)) for u in h)))
    reps=sorted(set(map(canonical,exps)),reverse=True)
    ids={e:reps.index(canonical(e)) for e in exps}
    d=len(reps)
    assert 1<=d<=12
    n=stream.read(1)[0]
    def array(*shape):
        a=np.frombuffer(stream.read(int(np.prod(shape))),dtype=np.uint8).reshape(shape)
        return a.astype(np.int64)
    mat=array(d,d)
    nf=array(d,n)
    act=array(3,n,n)
    # A second representation as functions, independent of polynomial reduction.
    pts=np.array(sorted({canonical(e) for e in product(*(groups[k] for k in label))}))
    assert len(pts)==d
    exp=np.array(reps)
    ev=sum(np.prod(pts[:,s,None]**exp.T[None,:,:],axis=1) for s in stabilizer)
    ev=ev*pow(len(stabilizer),-1,13)%13
    values=np.array([resultant(*p,t) for p in pts])
    assert rank(ev)==d and np.array_equal(mul(ev,mat.T),values[:,None]*ev%13)
    zero=values==0
    assert nnz(zero)==n
    r,cost['rem']=tensor(h,[(0,0,0)],q)
    rebuilt,cost['image']=tensor(h,reps,r,ids)
    assert np.array_equal(mat,rebuilt)
    free,forms,cost['reduce']=sweep(mat,d)
    assert len(free)==n and np.array_equal(forms,nf)
    basis=ev[zero][:,free]
    assert rank(basis)==n and np.array_equal(mul(basis,nf.T),ev[zero])
    charges=np.zeros(3,dtype=np.int64)
    x,y,z=pts[zero].T
    for k,value in enumerate((x+y+z,x*y+x*z+y*z,x*y*z)):
        assert np.array_equal(mul(basis,act[k].T),basis*value[:,None]%13)
        if not n:continue
        p=np.zeros((2,2,2),dtype=np.int64)
        for e in product(range(2),repeat=3):p[e]=int(sum(e)==k+1)
        m,bill=tensor(h,[reps[u] for u in free],p,ids)
        charges+=bill
        charges[:2]+=sum(pairs(v,nf) for v in m)
        assert np.array_equal(m@nf%13,act[k])
    cost['actions']=tuple(charges)
    power={}
    work=0
    if n:
        power[(0,0,0)]=nf[-1]
        for e in product(range(17),repeat=3):
            if not 0<sum(e)<=16:continue
            k=next(u for u,x in enumerate(e) if x)
            prev=list(e)
            prev[k]-=1
            v=power[tuple(prev)]
            work+=pairs(v,act[k])
            power[e]=v@act[k]%13
    cost['powers']=(work,work,0)
    return power,n,d


def finish(power,n,block):
    if not n:return (0,0,0),(0,0,0)
    slots=np.array([sum(x*power[e] for e,x in p.items())%13 for p in block])
    front=sum(nnz(power[e]) for p in block for e in p)
    chosen,inv,charge=sweep(slots,n,True)
    assert np.array_equal(slots[chosen]@inv%13,np.eye(n))
    front+=sum(pairs(slots[k],inv) for k in set(range(57))-set(chosen))
    basis=(front+charge[0],front+charge[1],charge[2])
    cross=work=0
    for i,j in multisets(chosen[1:],2):
        v=np.zeros(n,dtype=np.int64)
        for a,x in block[i].items():
            for b,y in block[j].items():
                z=power[tuple(k+l for k,l in zip(a,b))]
                work+=nnz(z)
                cross+=1
                v+=x*y*z
        work+=pairs(v%13,inv)
    return basis,(work+cross,work+int(n==56),0)


def check(root):
    block,a=expansion(H/'block.txt')
    cache={}
    sizes=[]
    for file in sorted(root.glob('*.cert')):
        m,t=map(int,file.stem.split('-'))
        n,actual=read(root,m,t)
        groups=partition(m)
        masks=[sum(1<<x for x in g) for g in groups]
        _,q,_,qc=formation(1,t)
        expected={'quartic':qc}
        factors=[]
        pieces=[]
        count=0
        with file.open('rb') as stream:
            for mask,g in zip(masks,groups):
                h=np.array([1])
                work=0
                for x in g:
                    work+=nnz(h) if x else 0
                    h=np.convolve(h,[-x,1])%13
                assert stream.read(len(g))==bytes(map(int,h[:-1]))
                factors.append(h[:-1])
                expected[f'node-{mask}']=(work,work,0)
            for label in multisets(range(len(groups)),3):
                cost={}
                power,dim,d=local(label,groups,factors,t,q,stream,cost)
                count+=d
                key='-'.join(str(masks[k]) for k in label)
                for stage,v in cost.items():expected[f'{stage}-{key}']=v
                if dim:pieces.append(power)
                if m==2**m.bit_count()-1 and t in (0,1,7):
                    payload=b''.join(v.astype(np.uint8).tobytes() for v in power.values())
                    assert len(payload)==969*dim
                    assert cache.setdefault((key,t),payload)==payload
                    sizes.append((dim,d))
            assert stream.read()==b''
        global_power={e:np.concatenate([piece[e] for piece in pieces]) for e in pieces[0]} if pieces else {}
        assert sum(len(piece[(0,0,0)]) for piece in pieces)==n
        expected['basis'],expected['emit']=finish(global_power,n,block)
        assert expected.keys()==actual.keys()
        for k,v in expected.items():
            assert actual[k]==v,(m,t,k,actual[k],v)
        pts,e=grid(m)
        assert count==len(pts)
        zero=[resultant(*p,t)==0 for p in pts]
        assert sum(zero)==n
        change,b=table(file.with_suffix('.table'),n)
        old=mul(e[zero],a[:57].T)
        free=[next(k for k,v in enumerate(change) if np.array_equal(v,row)) for row in np.eye(57)[:n]]
        new=np.zeros((n,57),dtype=np.int64)
        new[:,:n]=old[:,free]
        assert rank(new)==n and np.array_equal(mul(new,change.T),old)
        assert np.array_equal(mul(new,b[i,j].T),new[:,i]*new[:,j]%13)
    print('local',len(sizes),len(cache),sum(map(len,cache.values())),max(n for n,d in sizes),max(d for n,d in sizes))


if __name__=='__main__':check(Path(sys.argv[1]))
