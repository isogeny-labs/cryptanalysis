"""Find redundant quartic shifts by the dual of the grid evaluation matrix."""
import itertools as it
from functools import lru_cache
from math import comb
from search import cases,layer,quad

def coordinates(a,b,c):
    return (a+b+c)%13,(a*b+b*c+c*a)%13,a*b*c%13

def survivors(mask,t):
    for x,y,z in it.combinations_with_replacement([i for i in range(13) if mask>>i&1],3):
        a,b,c=quad(x,y)
        d,e,f=quad(z,t)
        if ((a*f-c*d)**2-(b*d-a*e)*(c*e-b*f))%13==0:
            yield x,y,z

@lru_cache(None)
def local(nodes):
    # Invert the small support grid in standard total-degree coordinates.
    pts=list(it.combinations_with_replacement(nodes,3))
    mons=[x for d in range(len(nodes)) for x in layer(d)]
    A=[]
    for i,point in enumerate(pts):
        x,y,z=coordinates(*point)
        A.append([x**a*y**b*z**c%13 for a,b,c in mons]+[int(i==j) for j in range(len(pts))])
    for j in range(len(pts)):
        k=next(i for i in range(j,len(pts)) if A[i][j])
        A[j],A[k]=A[k],A[j]
        inv=pow(A[j][j],-1,13)
        A[j]=[v*inv%13 for v in A[j]]
        for i in range(len(A)):
            if i!=j:
                A[i]=[(a-A[i][j]*b)%13 for a,b in zip(A[i],A[j])]
    return {p:{(a,b):row[len(pts)+i] for (a,b,c),row in zip(mons,A)
               if a+b+c==len(nodes)-1 and row[len(pts)+i]}
            for i,p in enumerate(pts)}

@lru_cache(None)
def top(mask,point):
    # The product vanishes when any node is outside the support.
    # Ignore the nonzero normalization at the target. Track u and v
    # degrees only, with the remaining weight belonging to r.
    nodes=tuple(sorted(set(point)))
    poly=local(nodes)[point]
    for z in range(13):
        if z not in nodes and mask>>z&1:
            nxt={}
            for (a,b),v in poly.items():
                for e,c in (((a+1,b),-z*z),((a,b+1),z),((a,b),-1)):
                    nxt[e]=(nxt.get(e,0)+v*c)%13
            poly=nxt
    return [poly.get((a,b),0) for a,b,c in layer(10)]

def spans(mask,points,idx):
    piv={}
    for point in points:
        coeff=top(mask,point)
        a=[coeff[i] for i in idx]
        for i,v in piv.items():
            a=[(x-a[i]*y)%13 for x,y in zip(a,v)]
        if any(a):
            i=next(i for i,x in enumerate(a) if x)
            inv=pow(a[i],-1,13)
            piv[i]=[x*inv%13 for x in a]
            if len(piv)==3:
                return True
    return False

if __name__=='__main__':
    panel=[]
    for mask,t,n in sorted(cases(),key=lambda case:case[2]):
        pts=list(survivors(mask,t))
        assert len(pts)==n
        panel.append((mask,t,pts))
    for idx in it.combinations(range(66),3):
        for mask,t,pts in panel:
            if not spans(mask,pts,idx):
                print(*idx,mask,t)
                break
        else:
            print(*idx,'success',*(layer(10)[i] for i in idx))
            break
