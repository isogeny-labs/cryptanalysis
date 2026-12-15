"""Coefficient-side scan. Inputs are multiplication actions only."""
import csv
from itertools import combinations, combinations_with_replacement, product
import json
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent.parent/'multiset_degree_20261214'))
import search


def candidates():
    pool = search.monomials(3)
    monos = ['0'*i+'1'*j+'2'*k for i,j,k in product(range(13),repeat=3) if i+j+k >= 2]
    for w in sorted(monos, key=lambda s: (len(s), s)):
        yield {w: 1}
    for degree in (2,3):
        for u,v in combinations(pool, 2):
            if len(v) == degree:
                for c in range(1,13):
                    yield {u: 1,v: c}


# One byte per component. All addition operands are reduced before reuse.
RED = bytes(i%13 for i in range(256))
SCALE = [bytes((a*i)%13 for i in range(256)) for a in range(13)]
INV = [0]+[pow(a,-1,13) for a in range(1,13)]


def packed(v):
    return int.from_bytes(v, 'little')


def unpack(z, n):
    return z.to_bytes(n, 'little').translate(RED)


def insert(piv, row):
    for j in range(len(row)):
        if row[j]:
            if piv[j] is None:
                piv[j] = packed(row.translate(SCALE[INV[row[j]]]))
                return True
            row = unpack(packed(row)+(13-row[j])*piv[j], len(row))
    return False


def reduced(w):
    return ''.join(d*(1+(w.count(d)-1)%12) for d in '012' if d in w)


class Scan:
    def __init__(self, case):
        self.case = case
        self.n = case.n
        self.old = [''.join(map(str,t)) for t in case.alg.basis]
        self.columns = {w:packed(bytes(case.vector(w))) for w in
                        ('0'*i+'1'*j+'2'*k for i,j,k in product(range(13), repeat=3))}
        self.cache = {}
        self.probes = 0
        self.orders = 0

    def products(self, w):
        if w not in self.cache:
            self.cache[w] = [self.columns[reduced(w+b)] for b in self.old[:self.case.h[4]]]
        return self.cache[w]

    def power(self, p):
        # Each step multiplies a power by the raw polynomial, collecting collisions.
        terms = {'':1}
        for _ in range(5):
            nxt = {}
            for u,x in terms.items():
                for v,y in p.items():
                    w = reduced(u+v)
                    nxt[w] = (nxt.get(w,0)+x*y)%13
            terms = {k:v for k,v in nxt.items() if v}
            yield [(self.products(w),x) for w,x in terms.items()]

    def degree(self, p):
        h, n = self.case.h, self.n
        powers = list(self.power(p))
        for L in (3,4,5):
            if sum(h[:L+1]) < n:
                continue
            width = n-h[L]
            piv = [None]*width
            rank = 0
            self.orders += 1
            for j, expansion in enumerate(powers[:L],1):
                for i in range(h[L-j]):
                    # Accumulate at most six scaled, reduced vectors (<=72 per byte).
                    if len(expansion) == 1:
                        v = expansion[0][0][i]
                    else:
                        v = sum(packed(unpack(cols[i],n).translate(SCALE[c]))
                                for cols,c in expansion)
                    self.probes += 1
                    if insert(piv, unpack(v,n)[h[L]:]):
                        rank += 1
                        if rank == width:
                            return L+1
        return 7


def scan(dest):
    with (dest/'actions.jsonl').open() as stream:
        cases = [search.Case(t,json.loads(next(stream))) for t in range(13)]
    pool = list(candidates())
    columns = []
    for case in cases:
        assert case.h[-1] == case.n and len(case.h) == 7 and case.alg.f.q == 13
        scanner = Scan(case)
        columns.append([scanner.degree(p) for p in pool])
        print('scan',case.t,scanner.orders,scanner.probes,case.work['raw_actions'],flush=True)
    with (dest/'scan.csv').open('w') as out:
        writer = csv.writer(out,lineterminator='\n')
        writer.writerow(['word1','word2','c']+list(range(13)))
        for p, degrees in zip(pool,zip(*columns)):
            u,*v = p
            writer.writerow([u,v[0] if v else '',p[v[0]] if v else 0,*degrees])
    return cases,pool,list(zip(*columns))


def best(cases):
    targets = []
    for case in cases:
        L = next(i for i in range(1,7) if sum(case.h[:i+1]) >= case.n)
        Q = next(i for i in range(1,7) if search.capacity(13,case.h,i,1,2)[0]>=case.n)
        targets.append((L+1,Q+1))
    return list(zip(*targets))


if __name__ == '__main__':
    cases,pool,profile = scan(Path(sys.argv[1]))
    targets = best(cases)
    for label, goal in [('best',targets[0]),('quad',targets[1]),('five',[5]*13),('six',[6]*13)]:
        print(label,goal)
        for cap in [2,3,36]:
            ids = [i for i,(p,d) in enumerate(zip(pool,profile))
                   if max(map(len,p))<=cap and all(x<=y for x,y in zip(d,goal))]
            print(label,cap,len(ids),pool[ids[0]] if ids else None)
    for t in range(13):
        print('first',t,[next((pool[i] for i,d in enumerate(profile)
                               if d[t]<=D and max(map(len,pool[i]))<=e),None)
                         for D in range(targets[0][t],7) for e in (2,3,36)])
