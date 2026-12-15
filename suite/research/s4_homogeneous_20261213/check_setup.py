"""Independent setup accounting by counting nonzeros in dense elimination."""
import numpy as np
from test_emission import load
from verify import expansion,PARENT


def check(name,block):
    meta,_=load(name)
    slots,a=expansion(block)
    work=np.hstack((a.T,np.eye(969,dtype=np.int16))).astype(np.int16)
    mul=add=sum(len(p)*len(q) for i,p in enumerate(slots) for q in slots[i:])
    inv=0
    i=0
    for j in range(1653):
        candidates=np.flatnonzero(work[i:,j])
        if not len(candidates):continue
        k=i+candidates[0]
        work[[i,k]]=work[[k,i]]
        nz=int(np.count_nonzero(work[i]))
        if work[i,j]!=1:
            inv+=1
            mul+=nz
            work[i]=work[i]*pow(int(work[i,j]),-1,13)%13
        targets=np.flatnonzero(work[:,j])
        targets=targets[targets!=i]
        add+=nz*len(targets)
        mul+=nz*len(targets)
        work[targets]=(work[targets]-work[targets,j,None]*work[i])%13
        i+=1
        if i==969:break
    assert i==969 and meta[:3]==[mul,add,inv]
    print(name,mul,add,inv)


if __name__=='__main__':
    from pathlib import Path
    check('orig',PARENT/'block.txt')
    check('new',Path('block.txt'))
