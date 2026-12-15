"""Shared elementary flag and product tables from ambient projection columns."""
from itertools import combinations_with_replacement as words
import json
from math import comb
from pathlib import Path
import sys

sys.path.insert(0,str(Path('../multiset_cubic_width_20261214').resolve()))
from construct import N, Space, chunks, combine, draw, packed, upto

MON = upto(3,12)
INDEX = {w:i for i,w in enumerate(MON)}


def unit(i):
    return bytes(i)+b'\1'


class Fiber:
    def __init__(self,f,pool):
        self.n = f.read(1)[0]
        proj = [packed(f.read(N)) for _ in range(N)]
        self.cols = [packed(combine(v,proj)) for v in pool]
        self.flag = Space()
        self.ranks = []
        space = Space()
        for d in range(7):
            for i in range(comb(d+2,3),comb(d+3,3)):
                space.insert(self.image(unit(i)))
            self.ranks.append(len(space.p))
        assert self.ranks[-1]==self.n

    def image(self,v):
        return combine(v,self.cols)[:self.n]

    def extend(self,v,j):
        # Trial insertions get private pivot dictionaries until all fibers agree.
        trial = Space()
        trial.p = self.flag.p.copy()
        tag = unit(j-1).ljust(self.n,b'\0')
        if trial.insert(tag+self.image(v),self.n) is None:
            return trial

    def reduce(self,v):
        neg = self.flag.insert(bytes(self.n)+self.image(v),self.n)
        assert neg is not None
        return bytes(-x%13 for x in neg)


def candidates(d,stream):
    end = comb(d+3,3)
    for i in range(comb(d+2,3),end):
        yield unit(i)
    for _ in range(256):
        yield bytes(next(stream) for _ in range(end))


def select(fibers):
    forms, = [x['forms'] for x in json.loads(
        Path('../multiset_grid_degree_20261214/witnesses.json').read_text()) if x['width']==7]
    stream = draw(5)
    # At each cutoff the number of low slots can rise by at most one,
    # and every still active restriction must fit that many low slots.
    count = [0]*7
    slots = []
    for j in range(1,1+max(f.n for f in fibers)):
        active = [f for f in fibers if f.n>=j]
        bound = [min(count[k]+1,min(f.ranks[k] for f in active)) for k in range(7)]
        steps = [b-a for a,b in zip(count,bound)]
        assert steps==sorted(steps) and steps[-1]==1
        slots.append((steps.index(1),j))
        count = bound
    # Fill lower degrees first, even when they occur later in the export.
    flag = [None]*len(slots)
    for d,j in sorted(slots):
        active = [f for f in fibers if f.n>=j]
        if d==3 and forms:
            options = [bytes(4)+bytes(forms.pop(0))]
        else:
            options = candidates(d,stream)
        for v in options:
            trials = [f.extend(v,j) for f in active]
            if all(trials):
                for f,trial in zip(active,trials):
                    f.flag = trial
                flag[j-1] = v.rstrip(b'\0')
                print(j,d,len(v)-v.count(0))
                break
        else:
            raise ValueError((j,d))
    return flag


def product(a,b):
    out = {}
    for u,x in zip(MON,a):
        if x:
            for v,y in zip(MON,b):
                if y:
                    i = INDEX[tuple(sorted(u+v))]
                    out[i] = (out.get(i,0)+x*y)%13
    return bytes(out.get(i,0) for i in range(max(out)+1))


def main(dest):
    pool = list(chunks(dest/'pool.bin'))
    assert len(pool)==len(MON)
    with (dest/'quotients.bin').open('rb') as f:
        fibers = [Fiber(f,pool) for _ in range(13)]
        assert not f.read()
    for t,f in enumerate(fibers):
        print(t,f.ranks)
    flag = select(fibers)
    (dest/'flag.json').write_text(json.dumps([list(v) for v in flag],separators=(',',':'))+'\n')
    products = {(i,j):product(flag[i],flag[j]) for i,j in words(range(1,len(flag)),2)}
    with (dest/'tables.bin').open('wb') as out:
        for f in fibers:
            for pair in words(range(1,f.n),2):
                out.write(f.reduce(products[pair]))


if __name__=='__main__':
    main(Path(sys.argv[1]))
