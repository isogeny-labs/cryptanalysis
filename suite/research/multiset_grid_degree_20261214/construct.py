"""Construct degree witnesses. The search and extensions use no fiber data."""
import csv
from itertools import combinations_with_replacement as words
import json
from pathlib import Path
from math import comb
import sys

N = 455
REDUCE = bytes(i%13 for i in range(256))
SCALE = [bytes(i*c%13 for i in range(256)) for c in range(13)]
PARENT = Path('../multiset_quadratic_grid_20261214/forms.json')
CAP = {3:12,4:8,5:6,6:5,7:5,8:4,10:4,12:3,14:3,29:2}


class Span:
    def __init__(self):
        self.pivots = {}

    def insert(self,v):
        # Reverse site order. Each byte sum is at most 24, so no carries.
        while v.count(0)!=N:
            j = len(v.rstrip(b'\0'))-1
            if j not in self.pivots:
                unit = v.translate(SCALE[pow(v[j],-1,13)])
                self.pivots[j] = [int.from_bytes(unit.translate(SCALE[-k]),'little') for k in range(13)]
                return True
            v = (int.from_bytes(v,'little')+self.pivots[j][v[j]]).to_bytes(N,'little').translate(REDUCE)
        return False


def draw(seed):
    mask = 2**64-1
    while True:
        seed = (seed+0x9e3779b97f4a7c15)&mask
        x = seed
        for shift,mult in [(30,0xbf58476d1ce4e5b9),(27,0x94d049bb133111eb)]:
            x = ((x ^ (x>>shift))*mult)&mask
        yield (x ^ (x>>31))%13


def candidates():
    original = json.loads(PARENT.read_text())
    moved = original.copy()
    moved.insert(1,moved.pop(12))
    for width in [3,4,5,6,8,12,29]:
        yield 'nested',width,0,moved[:width-3]
    for width in [6,12]:
        yield 'original',width,0,original[:width-3]
    for width,degree in [(7,3),(8,4),(10,3),(14,4)]:
        for seed in range(770,778):
            stream = draw(seed)
            yield 'draw',width,seed,[[next(stream) for k in range(2,degree+1)
                                    for _ in words(range(3),k)] for _ in range(width-3)]


def evaluate(w,cols):
    out = bytes([1])*N
    for i in w:
        out = bytes(a*b%13 for a,b in zip(out,cols[i]))
    return out


def build(dest):
    sites = [((x+y+z)%13,(x*y+x*z+y*z)%13,x*y*z%13) for x,y,z in words(range(13),3)]
    base = [bytes(c) for c in zip(*sites)]
    pool = [w for k in range(2,13) for w in words(range(3),k)]
    elementary = [evaluate(w,base) for w in pool]
    rows = list(zip(*elementary[:80]))
    winners = set()
    export = []
    for tag,width,seed,forms in candidates():
        if (tag,width) in winners:
            continue
        cols = base+[bytes(sum(a*b for a,b in zip(row,f))%13 for row in rows) for f in forms]
        span = Span()
        trace = []
        for degree in range(CAP[width]+1):
            for w in words(range(width),degree):
                span.insert(evaluate(w,cols))
            trace.append(len(span.pivots))
        print(tag,width,seed,trace,flush=True)
        extension = []
        if trace[-1]==N and trace[1]==width+1:
            winners.add((tag,width))
            affine = Span()
            for v in [bytes([1])*N]+cols:
                assert affine.insert(v)
            for i,v in enumerate(elementary):
                if affine.insert(v):
                    extension.append(i)
            assert len(extension)==454-width
        export.append(dict(tag=tag,width=width,seed=seed,forms=forms,ranks=trace,extension=extension))
    (dest/'witnesses.json').write_text(json.dumps(export,separators=(',',':'))+'\n')
    with (dest/'ranks.csv').open('w') as f:
        out = csv.writer(f,lineterminator='\n')
        out.writerow('tag width seed cap degree affine rank'.split())
        for r in export:
            d = max([1]+[len(pool[len(f)-1]) for f in r['forms']])
            out.writerow([r['tag'],r['width'],r['seed'],len(r['ranks'])-1,d,r['ranks'][1],r['ranks'][-1]])

    # The moved list can be extended by monomials or by redundant zeros.
    def degrees(r):
        first = max([1]+[len(pool[len(f)-1]) for f in r['forms']])
        result = [first]
        for i in r['extension']:
            result.append(max(result[-1],len(pool[i])))
        return result

    entries = [(r,degrees(r)) for r in export if r['extension']]
    nested = next(seq for r,seq in entries if r['tag']=='nested' and r['width']==29)
    with (dest/'frontier.csv').open('w') as f:
        out = csv.writer(f,lineterminator='\n')
        out.writerow('width regularity free independent nested_stop nested_independent prior'.split())
        for w in range(3,455):
            d = next(k for k in range(1,13) if comb(w+k,k)>=N)
            if w==454:
                free = independent = 12
            else:
                viable = [(r['width'],seq) for r,seq in entries
                          if r['width']<=w and len(r['ranks'])==d+1]
                free = min(seq[0] for _,seq in viable)
                independent = min(seq[w-width] for width,seq in viable)
            nf = 12 if w==454 else 6 if w>=5 else free
            ni = nested[w-29] if w>=29 else nf
            out.writerow([w,d+1,free,independent,nf,ni,12 if w>=30 else nf])


if __name__=='__main__':
    build(Path(sys.argv[1]))
