"""Degree-eleven obstruction on the full union, independent of synthesis."""
from itertools import combinations
from math import comb


def lines(union,fibers):
    result = []
    for a,b in combinations(sorted(union),2):
        delta = tuple((y-x)%13 for x,y in zip(a,b))
        first = next(i for i,x in enumerate(delta) if x)
        if a[first] or delta[first]!=1:
            continue
        line = {tuple((x+i*y)%13 for x,y in zip(a,delta)) for i in range(13)}
        if line<=union and any(len(line&s)>=2 for s in fibers):
            result.append(line)
    return result


def annihilators(rows,n):
    # Echelonize evaluation rows from the left and back-solve for
    # functionals on sites annihilating every polynomial through eleven.
    piv = {}
    for row in rows:
        v = list(row)
        for i in range(n):
            a = v[i]%13
            if not a:
                continue
            if i not in piv:
                inv = pow(a,-1,13)
                piv[i] = [x*inv%13 for x in v]
                break
            for j in range(i+1,n):
                v[j] -= a*piv[i][j]
    assert len(piv)==274
    for free in sorted(set(range(n))-piv.keys()):
        v = [int(j==free) for j in range(n)]
        for i in sorted(piv,reverse=True):
            v[i] = -sum(x*y for x,y in zip(v,piv[i]))%13
        assert all(sum(x*y for x,y in zip(v,r))%13==0 for r in rows)
        yield v


def obstruction(fibers,points,pool):
    union = set.union(*fibers)
    witnesses = lines(union,fibers)
    off = sorted(union-set.union(*witnesses))
    assert len(witnesses)==18 and len(off)==73
    assert all(sum(pow(i,k,13) for i in range(13))%13==0 for k in range(12))
    masks = {p:sum(1<<t for t,f in enumerate(fibers) if p in f) for p in off}
    order = sorted(union)
    idx = [points.index(p) for p in order]
    rows = [bytes(v[i] for i in idx) for v in pool[:comb(14,3)]]
    checks = list(annihilators(rows,len(idx)))
    weights = {p:[v[order.index(p)] for v in checks] for p in off}

    def count(left,chosen):
        if not left:
            assert any(sum(c)%13 for c in zip(*(weights[p] for p in chosen)))
            return 1
        first = left & -left
        return sum(count(left^m,chosen+[p]) for p,m in masks.items()
                   if m&first and m&left==m)

    assert count((1<<13)-1,[])==15129
