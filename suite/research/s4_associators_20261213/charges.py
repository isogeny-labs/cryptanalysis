"""Independent column sweep, preserving input order within each pivot search."""
import numpy as np


def charges(path):
    order=np.r_[57:1653,56:-1:-1]
    a=np.fromfile(path,dtype=np.uint8).reshape(1653,1653)[:,order].astype(np.int16)
    live=np.ones(1653,dtype=bool)
    scale=forward=back=0
    pivots={}
    for k in range(1653):
        candidates=np.flatnonzero(live & (a[:,k]!=0))
        if not len(candidates):
            continue
        p=candidates[0]
        live[p]=False
        targets=candidates[1:]
        tail=np.flatnonzero(a[p,k+1:])+k+1
        v=(a[p,tail]*pow(int(a[p,k]),-1,13))%13
        pivots[k]=(tail,v)
        scale+=len(tail)
        if len(targets) and len(tail):
            block=np.ix_(targets,tail)
            a[block]=(a[block]-a[targets,k,None]*v)%13
            forward+=len(targets)*len(tail)
    free=sorted(set(range(1653))-set(pivots),reverse=True)
    n=len(free)
    if n:
        forms=np.zeros((1653,n),dtype=np.int32)
        forms[free]=np.eye(n,dtype=np.int32)
        for k,(tail,v) in reversed(pivots.items()):
            rows=forms[tail]
            back+=np.count_nonzero(rows)
            forms[k]=(-v@rows)%13
    return n,scale,forward,back,len(pivots),int(n==56)
