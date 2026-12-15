"""Change bases using only old table bytes, dimensions and the frame optimizer."""
import csv
from itertools import combinations_with_replacement as pairs
import json
from math import comb
from pathlib import Path
import subprocess
import sys


def unit(n,i):
    return bytes(i)+b'\1'+bytes(n-i-1)


def mix(coeffs,rows):
    return bytes(sum(a*b for a,b in zip(coeffs,col))%13 for col in zip(*rows))


def invert(matrix):
    n = len(matrix)
    work = [v+unit(n,i) for i,v in enumerate(matrix)]
    for i in range(n):
        k = next(k for k in range(i,n) if work[k][i])
        work[i],work[k] = work[k],work[i]
        scale = pow(work[i][i],-1,13)
        work[i] = bytes(x*scale%13 for x in work[i])
        for j in range(n):
            if i!=j and work[j][i]:
                work[j] = mix([1,-work[j][i]],[work[j],work[i]])
    return [v[n:] for v in work]


def split(n,raw):
    # Each factor is represented by its identity in the old basis.
    actions = [[unit(n,k)] for k in range(1,4)]
    for i,j in pairs(range(1,n),2):
        v = raw.read(n)
        assert len(v)==n and max(v)<13
        if i<=3:
            actions[i-1].append(v)
        if i!=j and j<=3:
            actions[j-1].append(v)
    parts = [((),unit(n,0))]
    steps = 0
    for action in actions:
        assert len(action)==n
        refined = []
        for point,e in parts:
            powers = [e]
            for _ in range(12):
                powers.append(mix(powers[-1],action))
                steps += 1
            for a in range(13):
                # e(1-(X-a)^12). In F13 the binomial signs cancel.
                coeffs = [int(i==0)-pow(a,12-i,13) for i in range(13)]
                v = mix(coeffs,powers)
                if any(v):
                    refined.append((point+(a,),v))
        parts = refined
    assert len(parts)==n
    return list(zip(*parts)),steps


def frame_search(exe,points):
    data = [len(points)]+[c for p in points for c in p]
    result = subprocess.check_output([exe],input=' '.join(map(str,data)),text=True)
    total,valid,ties,best,*frame = map(int,result.split())
    assert total==comb(len(points),4) and len(frame)==4
    return dict(total=total,valid=valid,ties=ties,best=best,frame=frame)


def change(points,atoms,frame):
    n = len(points)
    kept = len(frame)-1
    other = [i for i in range(n) if i not in frame]
    forward = [unit(n,i) for i in range(kept+1)]+[atoms[i] for i in other]
    backward = invert(forward)
    affine = [[1,*p[:kept]] for p in points]
    inv = invert([bytes(affine[i]) for i in frame])
    # Values are row vectors, so the coefficient map is the transposed inverse.
    rhs = []
    for i,j in pairs(range(1,n),2):
        if j<=kept:
            prod = [v[i]*v[j]%13 for v in affine]
            c = mix([prod[k] for k in frame],list(zip(*inv)))
            residual = [(prod[k]-sum(x*y for x,y in zip(c,affine[k])))%13 for k in other]
            row = list(c)+residual
        else:
            row = [0]*n
            row[j] = affine[other[j-kept-1]][i] if i<=kept else int(i==j)
        rhs.append([[k,x] for k,x in enumerate(row) if x])
    return dict(forward=list(map(list,forward)),backward=list(map(list,backward)),rhs=rhs)


def main(dest,exe):
    systems = []
    with Path('../multiset_reg_two_20261214/audit.csv').open() as f:
        sizes = [int(r['n']) for r in csv.DictReader(f)]
    with (dest/'tables.bin').open('rb') as raw:
        for t,n in enumerate(sizes):
            (points,atoms),steps = split(n,raw)
            search = frame_search(exe,points)
            pure = change(points,atoms,[0])
            mixed = change(points,atoms,search['frame'])
            assert search['best']==comb(n,2)+sum(map(len,mixed['rhs']))
            systems.append(dict(steps=steps,search=search,pure=pure,mixed=mixed))
            print(t,steps,search,flush=True)
        assert not raw.read()
    (dest/'changes.json').write_text(json.dumps(systems,separators=(',',':'))+'\n')


if __name__=='__main__':
    main(Path(sys.argv[1]),sys.argv[2])
