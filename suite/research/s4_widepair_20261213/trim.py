"""Check omitted multiplier coordinates on the kernel of multiplication."""
from math import comb
from random import Random

import numpy as np
from audit import grid,rank,resultant

def inverse(v):
    n=len(v)
    a=np.hstack((v,np.eye(n,dtype=int))).astype(np.int16)
    for i in range(n):
        j=i+np.flatnonzero(a[i:,i])[0]
        a[[i,j]]=a[[j,i]]
        a[i]=a[i]*pow(int(a[i,i]),-1,13)%13
        c=a[:,i].copy()
        c[i]=0
        a[:,i:]=(a[:,i:]-c[:,None]*a[i,i:])%13
    return a[:,n:]

def constraints():
    checks={12:[],13:[]}
    for mask in range(8192):
        w=mask.bit_count()
        if w<12:continue
        xyz,v=grid(mask)
        b=inverse(v[:,:len(v)])
        assert np.array_equal((v[:,:len(v)].astype(float)@b)%13,np.eye(len(v)))
        for t in range(13):
            indices=[i for i,p in enumerate(xyz) if not resultant(*p,t)]
            checks[w].append(b[:,indices])
    return checks

def find():
    rng=Random(0)
    for w,matrices in constraints().items():
        matrices.sort(key=lambda a:a.shape[1])
        m=comb(w+2,3)
        for i in range(256):
            indices=sorted(rng.sample(range(comb(w+1,3) if i<64 else 0,m),10))
            if all(rank(a[indices])==10 for a in matrices):
                print(w,i,*indices,flush=True)
                break
        else:print(w,'no selection',flush=True)

if __name__=='__main__':
    find()
