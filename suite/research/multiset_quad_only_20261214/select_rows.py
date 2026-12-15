"""Search in the quotient maps, without any target sites."""
import csv
import json
from math import comb
from pathlib import Path
import sys

parent = Path('../multiset_cubic_width_20261214')
sys.path.insert(0,str(parent.resolve()))
from construct import N, Space, chunks, columns, combine, draw, packed, relations, upto


def size(row):
    return len(row)-row.count(0)


def permutations(cols,stream):
    # Random keys with stable index tie breaking.
    order = sorted(range(len(cols)),key=lambda i:tuple(next(stream) for _ in range(5)))
    for r in relations([cols[i] for i in order]):
        v = bytearray(len(cols))
        for i,c in zip(order,r):
            v[i] = c
        yield bytes(v)


def sparse(cols,stream,k):
    candidates = [r for _ in range(32) for r in permutations(cols,stream)]
    chosen = []
    span = Space()
    for row in sorted(candidates,key=size):
        if span.insert(row) is None:
            chosen.append(row)
            if len(chosen)==k:
                return chosen
    raise ValueError('insufficient candidates')


def block(w,rows):
    index = {u:i for i,u in enumerate(upto(w,3))}
    span = Space()
    for v in upto(w,1):
        offsets = [index[tuple(sorted(u+v))] for u in upto(w,2)]
        for r in rows:
            a = bytearray(len(index))
            for j,c in zip(offsets,r):
                a[j] = c
            span.insert(bytes(a))
    return len(span.p)


def search(t,n,w,cols,writer):
    kernel = list(relations(cols))
    assert len(kernel)==len(cols)-n and not list(relations(cols[:w+1]))
    need = comb(w+3,3)-n
    k = (need+w)//(w+1)
    stream = draw(4+t)
    rows = sparse(cols,stream,k)
    rank = block(w,rows)
    writer.writerow([t,sum(map(size,rows)),rank,need])
    assert rank==need
    return [list(r) for r in rows]


def main(dest):
    pool = dict(zip(upto(3,12),map(packed,chunks(dest/'pool.bin')),strict=True))
    forms, = [x['forms'] for x in json.loads(
        Path('../multiset_grid_degree_20261214/witnesses.json').read_text()) if x['width']==7]
    g = draw(3)
    forms.extend([[next(g) for _ in range(k)] for k in (31,16,16)])
    g = draw(4)
    forms.extend([[next(g) for _ in range(31)] for _ in range(2)])
    spaces = {w:list(columns(forms[:w-3],pool,2)) for w in (8,10,12)}
    systems = {}
    with (dest/'quotients.bin').open('rb') as f, (dest/'search.csv').open('w') as trace:
        writer = csv.writer(trace,lineterminator='\n')
        writer.writerow('t support rank need'.split())
        for t in range(13):
            n = f.read(1)[0]
            w = next(i for i in range(1,13) if (i+1)*(comb(i+2,2)-n)>=comb(i+3,3)-n)
            proj = [packed(f.read(N)) for _ in range(N)]
            cols = [combine(v,proj)[:n] for v in spaces[w]]
            systems[t] = search(t,n,w,cols,writer)
        assert not f.read()
    (dest/'quadratics.json').write_text(json.dumps(dict(forms=forms,systems=systems),
                                                  separators=(',',':'))+'\n')


if __name__=='__main__':
    main(Path(sys.argv[1]))
