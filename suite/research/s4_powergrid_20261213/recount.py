"""Recount costs using dense coefficient slices and column-oriented elimination."""
from itertools import combinations_with_replacement, product
import numpy as np

nnz=np.count_nonzero


def formation(w,t):
    h=np.array([1])
    node=0
    for x in range(w):
        node+=nnz(h) if x else 0
        h=np.convolve(h,[-x,1])%13
    # Dense convolution of 3-variable tensors. Charge by support before each operation.
    count=np.zeros(3,dtype=np.int64)
    def val(e,c=1):
        a=np.zeros(tuple(i+1 for i in e),dtype=np.int64)
        a[e]=c
        return a
    def const(c):return val((0,0,0),c)
    def plus(a,b,s=1):
        count[1]+=nnz(b)
        z=np.zeros(np.maximum(a.shape,b.shape),dtype=np.int64)
        for p,k in ((a,1),(b,s)):
            z[tuple(map(slice,p.shape))]+=k*p
        return z%13
    def times(a,b):
        count[:2]+=nnz(a)*nnz(b)
        z=np.zeros(np.add(a.shape,b.shape)-1,dtype=np.int64)
        for e in zip(*np.nonzero(a)):
            z[tuple(map(slice,e,np.add(e,b.shape)))]+=a[e]*b
        return z%13
    def quad(x,y):
        s,d,p=plus(x,y),plus(x,y,-1),times(x,y)
        m,l=plus(p,const(1),-1),plus(p,const(1))
        return (times(d,d),plus(times(const(11),times(s,l)),const(4),-1),
                plus(times(m,m),times(const(4),s),-1))
    x,y,z=[val(tuple(e)) for e in np.eye(3,dtype=int)]
    a,b,c=quad(x,y)
    d,e,f=quad(z,const(t))
    def minor(a,b,c,d):return plus(times(a,b),times(c,d),-1)
    p,q,r=minor(a,f,c,d),minor(a,e,b,d),minor(b,f,c,e)
    return h[:-1],minor(p,p,q,r),(node,node,0),tuple(count)


def tensor(h,reps,p):
    w=len(h)
    shape=np.add(p.shape,w-1)
    a=np.zeros((*shape,len(reps)),dtype=np.int16)
    for j,e in enumerate(reps):
        a[tuple(map(slice,e,np.add(e,p.shape)))+(j,)]=p
    base=list(combinations_with_replacement(range(w),3))[::-1]
    ids={e:i for i,e in enumerate(base)}
    out=np.zeros((len(reps),len(base)),dtype=np.int16)
    scaled=added=0
    for e in product(*(range(k-1,-1,-1) for k in shape)):
        v=a[e]
        count=nnz(v)
        if not count:continue
        if max(e)<w:
            added+=count
            out[:,ids[tuple(sorted(e))]]+=v
        else:
            k=next(i for i,x in enumerate(e) if x>=w)
            for j in np.flatnonzero(h):
                u=list(e)
                u[k]+=j-w
                b=a[tuple(u)]
                b[:]=(b-v*int(h[j]))%13
                scaled+=count
    return out%13,(scaled,scaled+added,0)


def sweep(mat,limit,augment=False):
    a=mat.astype(np.int64)
    d=len(a)
    if augment:a=np.column_stack((a,np.eye(d,dtype=np.int64)))
    live=np.ones(d,dtype=bool)
    piv={}
    for k in range(limit):
        ids=np.flatnonzero(live & (a[:,k]!=0))
        if not len(ids):continue
        first=ids[0]
        live[first]=False
        v=a[first,k+1:]*pow(int(a[first,k]),-1,13)%13
        # For the augmented pass the last independent row is known only after the sweep.
        piv[k]=(first,ids[1:],v)
        a[ids[1:],k+1:]=(a[ids[1:],k+1:]-a[ids[1:],k,None]*v)%13
    last=max((x[0] for x in piv.values()),default=-1) if augment else d-1
    free=sorted(set(range(limit))-piv.keys())
    chosen=sorted(x[0] for x in piv.values())
    forms=np.zeros((limit,limit if augment else len(free)),dtype=np.int64)
    if free:forms[free]=np.eye(len(free),dtype=int)
    scale=ops=0
    for k,(_,targets,v) in reversed(piv.items()):
        scale+=nnz(v)
        ops+=nnz(v)*nnz(targets<=last)
        tail=v[:limit-1-k]
        ops+=nnz(forms[k+1:][tail!=0])
        form=-tail@forms[k+1:]
        if augment:form+=v[limit-1-k:][chosen]
        forms[k]=form%13
    return (chosen if augment else free),forms,(scale+ops,ops,len(piv))


def pairs(v,b):
    return int((v!=0).astype(np.int64)@nnz(b,axis=1))


def recount(w,t,n,image,nf,actions,block):
    h,q,node,quartic=formation(w,t)
    reps=list(combinations_with_replacement(range(w),3))[::-1]
    matrix,assembly=tensor(h,reps,q)
    assert np.array_equal(matrix,image)
    free,forms,red=sweep(matrix,len(reps))
    assert np.array_equal(forms,nf)
    action=np.zeros(3,dtype=np.int64)
    for s in range(3):
        p=np.zeros((2,2,2),dtype=np.int16)
        for e in product(range(2),repeat=3):
            p[e]=int(sum(e)==s+1)
        m,charge=tensor(h,[reps[k] for k in free],p)
        action+=charge
        action[:2]+=sum(pairs(v,forms) for v in m)
        assert np.array_equal(m@forms%13,actions[s])
    costs=[node,quartic,assembly,red,tuple(action)]
    if n==0:return costs+[(0,0,0)]*3
    power={(0,0,0):forms[-1]}
    work=0
    for e in product(range(17),repeat=3):
        if not 0<sum(e)<=16:continue
        k=next(i for i,x in enumerate(e) if x)
        v=list(e)
        v[k]-=1
        z=power[tuple(v)]
        work+=pairs(z,actions[k])
        power[e]=z@actions[k]%13
    costs.append((work,work,0))
    slots=np.array([sum(x*power[e] for e,x in p.items())%13 for p in block])
    front=sum(nnz(power[e]) for p in block for e in p)
    chosen,inv,charge=sweep(slots,n,True)
    assert np.array_equal(slots[chosen]@inv%13,np.eye(n))
    front+=sum(pairs(slots[k],inv) for k in set(range(57))-set(chosen))
    costs.append((front+charge[0],front+charge[1],charge[2]))
    cross=work=0
    for i,j in combinations_with_replacement(chosen[1:],2):
        v=np.zeros(n,dtype=np.int64)
        for a,x in block[i].items():
            for b,y in block[j].items():
                z=power[tuple(k+l for k,l in zip(a,b))]
                work+=nnz(z)
                cross+=1
                v+=x*y*z
        work+=pairs(v%13,inv)
    return costs+[(work+cross,work+int(n==56),0)]
