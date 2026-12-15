"""Search nested graph coordinates in filtered quotient bases."""
import csv
from itertools import combinations, combinations_with_replacement as words, product
import json
from pathlib import Path
import sys

prior = Path(__file__).resolve().parent.parent/'multiset_sparse_20261214'
sys.path.insert(0,str(prior))
import scan

SMALL = (2,3,6,9)
PAIR = (1,5,10,12,4,8,11,7)
TRIPLE = (3,6,2,9,0)
FIX = '0001'


def target(a,t):
    if a==1:
        return 4 if t in SMALL else 5
    if a==2:
        return 5 if t==0 else 4
    assert a==3
    return 3 if t in SMALL else 4


def inputs(dest):
    with (dest/'actions.jsonl').open() as stream:
        return [scan.search.Case(t,json.loads(next(stream))) for t in range(13)]


def roots(dest):
    with (dest/'scan.csv').open() as stream:
        data = list(csv.reader(stream))[1:]
    return [w for w,v,c,*ds in data if not v and
            all(int(d)==target(1,t) for t,d in enumerate(ds))]


class Search:
    def __init__(self,cases):
        self.cases = cases
        self.trace = []
        self.probes = 0

    def rank(self,t,polys,L):
        assert L<=4 and all(1<=len(p)<=2 for p in polys)  # at most 16 summands per byte
        case = self.cases[t]
        h = case.h
        piv = [None]*(case.n-h[L])
        total = h[L]
        for j in range(1,L+1):
            for indices in words(range(len(polys)),j):
                expansion = list(product(*(polys[i].items() for i in indices)))
                for b in case.alg.basis[:h[L-j]]:
                    self.probes += 1
                    tail = ''.join(map(str,b))
                    v = 0
                    for terms in expansion:
                        c = 1
                        for _,a in terms:
                            c = c*a%13
                        key = scan.reduced(tail+''.join(w for w,_ in terms))
                        row = bytes(case.vector(key)[h[L]:])
                        v += scan.packed(row.translate(scan.SCALE[c]))
                    if scan.insert(piv,scan.unpack(v,len(piv))):
                        total += 1
                        if total==case.n:
                            return total
        return total

    def test(self,polys,ts):
        for t in ts:
            L = target(len(polys),t)-1
            r = self.rank(t,polys,L)
            self.trace.append([polys,t,L,r])
            if r < self.cases[t].n:
                return False
        return True

    def mono(self,seq,ts):
        return self.test([{w:1} for w in seq],ts)


def binomials(search):
    # Require two distinct top terms per definition, with disjoint supports.
    def options(e):
        layer = [w for w in scan.search.monomials(e) if len(w)==e]
        for x,y in combinations(layer,2):
            for c in range(1,13):
                yield {x:1,y:c}
    for x in options(4):
        if not search.test([x],range(13)):
            continue
        for y in options(4):
            if x.keys() & y.keys() or not search.test([x,y],PAIR):
                continue
            for z in options(2):
                if search.test([x,y,z],TRIPLE):
                    return [x,y,z]
    raise ArithmeticError('no disjoint binomials')


def save(dest,name,data):
    (dest/name).write_text(json.dumps(data,separators=(',',':'))+'\n')


def run(dest):
    first = roots(dest)
    assert len(first)==72 and FIX in first
    search = Search(inputs(dest))
    pool = scan.search.monomials(4)
    pairs = [(x,y) for x in first if len(x)==4 for y in pool
             if len(y)==4 and x!=y and search.mono((x,y),PAIR)]
    triples = [(x,y,z) for x,y in pairs for z in pool
               if z not in (x,y) and search.mono((x,y,z),TRIPLE)]
    assert any(x==FIX and len(z)==2 for x,y,z in triples)
    print('pairs',pairs,'triples',len(triples),flush=True)
    print('mono',len(search.trace),search.probes,flush=True)
    strict = binomials(search)
    print('strict',strict,flush=True)
    print('total ranks',len(search.trace),'probes',search.probes,
          'raw_actions',sum(c.work['raw_actions'] for c in search.cases),flush=True)
    save(dest,'trace.json',search.trace)
    save(dest,'winners.json',dict(pairs=pairs,triples=triples,strict=strict))


if __name__=='__main__':
    run(Path(sys.argv[1]))
