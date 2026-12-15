"""Independent translation of the unshifted rows of the #2825 stream."""
import csv
import lzma
from collections import Counter
from itertools import combinations_with_replacement
from pathlib import Path
import sys

ROOT=Path(__file__).resolve().parent

def plus(x,y):
    return tuple(i+j for i,j in zip(x,y))

def reference(base,target,table):
    b=[tuple(map(int,s)) for s in (ROOT/'block.txt').read_text().split()]
    multipliers=sorted([(i,j,k) for i in range(11) for j in range(11-i)
                        for k in range(11-i-j)],key=lambda x:(sum(x),x))
    pairs={}
    counts=Counter()
    print('B',*(ROOT/'block.txt').read_text().split(),file=target)
    for i,j in combinations_with_replacement(range(len(b)),2):
        anchor=pairs.setdefault(plus(b[i],b[j]),(i,j))
        if (i,j)!=anchor:
            print('C',i,j,*anchor,file=target)
    assert len(pairs)==680
    grid=list(combinations_with_replacement(range(12),2))
    old=[tuple(map(int,s)) for s in next(base).split()[1:]]
    for line in base:
        if not line.startswith(('G ','Q ')):
            continue
        tag,key,index,shift,terms=line.split(maxsplit=4)
        if shift!='0':
            continue
        raw=[]
        for term in terms.split():
            c,i,j=map(int,term.split(','))
            raw.append((c,plus(old[i],old[j])))
        for s,delta in enumerate(multipliers):
            u,v,r=delta
            if tag=='G':
                i,j=grid[int(index)]
                if sum(delta)>3 or (j<11 and v+r) or (i<11 and r):
                    continue
            elif delta in {(0,0,10),(0,1,9),(0,2,8)}:
                continue
            shifted=[]
            for c,e in raw:
                x,y=pairs[plus(e,delta)]
                shifted.append(f'{c},{x},{y}')
            counts[tag,key]+=len(raw)
            print(tag,key,index,s,*shifted,file=target)
    print('mask,t,dim,linear_rank,trim_rank,grid_terms,quartic_terms',file=table)
    with lzma.open(ROOT.parent/'s4_blocks_20261213/results.csv.xz','rt') as f:
        for row in csv.DictReader(f):
            mask,t,n=row['mask'],row['t'],row['dim']
            print(mask,t,n,n,3,counts['G',mask],counts['Q',t],sep=',',file=table)

if __name__=='__main__':
    with open(sys.argv[1]) as base, open(sys.argv[2],'w') as target, open(sys.argv[3],'w') as table:
        reference(base,target,table)
