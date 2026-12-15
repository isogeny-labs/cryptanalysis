"""Compute exact-cover syndromes on the two incidence components."""
from collections import Counter
from dictionary import bits, incidence, sys, Path, defaultdict
from color import columns, Space
from math import comb

A = bits(0,1,5,12)
B = bits(4,8,10,11)
C = bits(2,9)
D = bits(3,6)
E = bits(7)


def dual(points,d):
    n = len(points)
    s = Space()
    for k,v in enumerate(columns(points)):
        if k==comb(d+3,3):
            break
        s.insert(bytes(n)+v,n)
    free = sorted(set(range(n))-{i-n for i in s.p})
    for j,i in enumerate(free):
        s.insert(bytes(j)+b'\1'+bytes(n-j-1)+bytes(i)+b'\1'+bytes(n-i-1),n)
    return {p:s.insert(bytes(n+i)+b'\1'+bytes(n-i-1),n)[:len(free)]
            for i,p in enumerate(points)}


def cover(masks,domain,left,path=()):
    if not left:
        yield path
        return
    first = left&-left
    for p,mask in masks.items():
        part = mask&domain
        if part&first and part&left==part:
            yield from cover(masks,domain,left^part,path+(p,))


def sig(c,z,sign=1):
    return bytes(sign*sum(v)%13 for v in zip(*(z[p] for p in c)))


def check(masks,scope,d):
    z = dual(sorted(p for p,m in masks.items() if m&scope),d)
    left = scope&(A|D|E)
    right = scope^left
    L = Counter(sig(c,z) for c in cover(masks,scope,left))
    R = Counter(sig(c,z,-1) for c in cover(masks,scope,right))
    print(scope,d,len(next(iter(z.values()))),sum(L.values()),sum(R.values()),sum(L[s]*R[s] for s in L),len(L.keys()&R.keys()),flush=True)


if __name__=='__main__':
    masks,sizes = incidence(Path(sys.argv[1]))
    check(masks,A|B,9)
    for extra in (E,D|E,C,C|E,4|E,D,8|E,4|8):
        check(masks,A|B|extra,10)
