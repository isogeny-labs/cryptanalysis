"""Derive final rows independently from the original unpruned stream."""
import sys
from itertools import combinations_with_replacement
from test_blocks import block, add, minimum

b=block()
pairs={}
for i,j in combinations_with_replacement(range(len(b)),2):
    pairs.setdefault(add(b[i],b[j]),(i,j))
selected=minimum(b)[0]
grid=list(combinations_with_replacement(range(12),2))
with open(sys.argv[1]) as src:
    for line in src:
        if line.startswith('G '):
            _,_,index,shift,_=line.split(maxsplit=4)
            i,j=grid[int(index)]
            if shift in ('0','3') or (shift=='2' and j==11) or (shift=='1' and i==11):
                print(line,end='')
        elif line.startswith('Q '):
            _,t,index,shift,*terms=line.split()
            if shift!='0':
                continue
            for s in selected:
                shifted=[]
                for term in terms:
                    c,i,j=map(int,term.split(','))
                    x,y=pairs[add(add(b[i],b[j]),b[s])]
                    shifted.append(f'{c},{x},{y}')
                print('Q',t,0,s,*shifted)
        else:
            print(line,end='')
