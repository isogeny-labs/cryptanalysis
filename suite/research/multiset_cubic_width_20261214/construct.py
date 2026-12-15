"""Synthesis in a shared algebra. No fiber coordinates or evaluations as inputs."""
from itertools import combinations_with_replacement as words
import json
from math import comb
from pathlib import Path
import sys

sys.path.insert(0,str(Path('../multiset_seven_cuts_20261214').resolve()))
from test_seven_cuts import N, REDUCE, SCALE, combine, packed, draw, chunks


def upto(w,d):
    return [u for k in range(d+1) for u in words(range(w),k)]


class Space:
    def __init__(self):
        self.p = {}

    def insert(self,v,stop=0):
        # Optional low lanes carry the same row operations on the identity.
        while (i:=len(v.rstrip(b'\0'))-1)>=stop:
            if i not in self.p:
                unit = v.translate(SCALE[pow(v[i],-1,13)])
                self.p[i] = [int.from_bytes(unit.translate(SCALE[-a]),'little') for a in range(13)]
                return None
            v = (int.from_bytes(v,'little')+self.p[i][v[i]]).to_bytes(len(v),'little').translate(REDUCE)
        return v[:stop]


def relations(columns):
    space = Space()
    for i,v in enumerate(columns):
        tag = bytes(i)+b'\1'+bytes(len(columns)-1-i)
        row = space.insert(tag+v,len(tag))
        if row:
            yield row


def columns(forms,pool,d):
    variables = [{(i,):1} for i in range(3)]
    variables.extend(dict(zip(upto(3,4)[4:],f)) for f in forms)
    polys = {():{():1}}
    for word in upto(len(variables),d):
        if word:
            p = {}
            for x,a in polys[word[:-1]].items():
                for y,b in variables[word[-1]].items():
                    k = tuple(sorted(x+y))
                    p[k] = (p.get(k,0)+a*b)%13
            polys[word] = p
        p = polys[word]
        yield combine(bytes(p.values()),[pool[k] for k in p])


def fits(forms,pool,maps):
    cols = list(columns(forms,pool,2))
    for n,proj in maps:
        space = Space()
        for i,v in enumerate(cols):
            if space.insert(combine(v,proj)) is not None and i<len(forms)+4:
                return False
        if len(space.p)!=n:
            return False
    return True


def select(pool,groups):
    original, = [x['forms'] for x in json.loads(
        Path('../multiset_grid_degree_20261214/witnesses.json').read_text()) if x['width']==7]
    for i in reversed(range(4)):
        start = original[:i]+original[i+1:]
        if fits(start,pool,groups[6]):
            break
    else:
        raise ValueError('no width six subset')
    start.append(original[i])
    for seed in range(775,1775):
        g = draw(seed-772)
        forms = start+[[next(g) for _ in range(k)] for k in (31,16,16)]
        if all(fits(forms[:w-3],pool,groups[w]) for w in (8,9,10)):
            return dict(forms=forms,omitted=i,seed=seed)
    raise ValueError('seed cap')


def extend(w,known,rows):
    mons = upto(w,3)
    index = {u:i for i,u in enumerate(mons)}
    cut = comb(w+2,2)
    chosen = []
    old = len(known.p)
    for r in rows:
        if not any(r[cut:]) and known.insert(r) is None:
            chosen.append(r)
    for q in chosen:
        for j in range(w):
            row = bytearray(len(mons))
            for u,c in zip(mons,q):
                if c:
                    row[index[tuple(sorted(u+(j,)))]] = c
            known.insert(bytes(row))
    b,f = len(chosen),len(known.p)-old
    for r in rows:
        if known.insert(r) is None:
            chosen.append(r)
    assert f==(w+1)*b

    return [list(r.rstrip(b'\0')) for r in chosen]


def main(dest):
    pool = dict(zip(upto(3,12),map(packed,chunks(dest/'pool.bin')),strict=True))
    groups = {}
    with (dest/'quotients.bin').open('rb') as f:
        for t in range(13):
            n = f.read(1)[0]
            w = next(i for i in range(11) if comb(i+2,2)>=n)
            proj = [packed(f.read(N)) for _ in range(N)]
            groups.setdefault(w,{})[t] = n,proj
        assert not f.read()
    n,proj = groups[8][7]
    with (dest/'pool.bin').open('rb') as f:
        space = Space()
        for d in range(8):
            for _ in words(range(3),d):
                space.insert(combine(f.read(N),proj)[:n])
            print(d,len(space.p))
        assert len(space.p)==n
    out = select(pool,{w:list(group.values()) for w,group in groups.items()})
    print(out['omitted'],out['seed'])
    out.update(common={},target={})
    previous = []
    for w,group in sorted(groups.items()):
        cols = list(columns(out['forms'][:w-3],pool,3))
        common = list(relations(cols))
        # Retain all earlier common rows, indexed in the new word order.
        mons = upto(w,3)
        known = Space()
        for poly in previous:
            assert known.insert(bytes(poly.get(u,0) for u in mons)) is None
        extra = extend(w,known,common)
        out['common'][w] = extra
        previous.extend(dict(zip(mons,r)) for r in extra)
        assert len(previous)==len(common)
        for t,(n,proj) in group.items():
            known = Space()
            for row in common:
                known.insert(row)
            rows = list(relations([combine(v,proj)[:n] for v in cols]))
            out['target'][t] = extend(w,known,rows)
            assert len(known.p)==len(cols)-n
    (dest/'equations.json').write_text(json.dumps(out,separators=(',',':'))+'\n')


if __name__=='__main__':
    main(Path(sys.argv[1]))
