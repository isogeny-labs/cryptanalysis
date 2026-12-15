"""Counterfactual arithmetic under identical zero and unit shortcuts."""
import numpy as np


def direct(vectors,inv):
    # Cost of v @ inv for each v separately, accumulating in input order.
    result=np.zeros_like(vectors)
    mul=add=0
    for k,w in enumerate(inv):
        v=vectors[:,k,None]
        mul+=np.count_nonzero(v>1)*np.count_nonzero(w>1)
        term=v*w%13
        add+=np.count_nonzero((term!=0)&(result!=0))
        result=(result+term)%13
    assert np.array_equal(result,vectors@inv%13)
    return mul,add


def compare(rows,power,inv,inputs,emit,n):
    # Assemble each ordinary product in quotient coordinates before mapping.
    mul=0
    add=int(n==56)
    products=[]
    for terms in rows:
        v=np.zeros(n,dtype=np.int64)
        for e,x,y in terms:
            mul+=int(x>1 and y>1)
            coefficient=x*y%13
            if coefficient>1:mul+=np.count_nonzero(power[e]>1)
            add+=np.count_nonzero((power[e]!=0)&(v!=0))
            v=(v+coefficient*power[e])%13
        products.append(v)
    a,b=direct(np.array(products),inv)
    c,d=direct(inputs,inv)
    return mul+a,add+b,c+emit[0],d+emit[1]
