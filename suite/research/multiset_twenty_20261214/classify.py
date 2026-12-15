from pathlib import Path
from collections import Counter
import sys
root=Path(sys.argv[1])
parent=Path(sys.argv[2])
m=list(map(int,(parent/'masks').read_text().split()))
L=7475
def read(files,h):
    rows=set()
    for file in files:
        for line in file.read_text().splitlines():
            s,*row=map(int,line.split())
            if (s&L).bit_count()!=8-h or not s&516 or not s&72 or s&128:continue
            for i in range(13):
                if s>>i&1:assert sum((m[j]>>i)&1 for j in row)==1
            rows.add((s,tuple(sorted(row))))
    return rows
six=read(root.glob('l?-*-*'),2)
seven=read([parent/'low.txt'],1)
def projection(s,row,t):
    return (t,tuple(p for p in row if m[p]&t))
reduced={projection(s,row,s^(1<<i)) for s,row in seven for i in range(13) if s&L&(1<<i)}
def heavy(s,row):
    return all(any((m[p]&t).bit_count()>=2 and m[p]&s&t for p in row) for t in (4130,2320))
assert all(heavy(*r) for r in six)
reduced={r for r in reduced if heavy(*r)}
print('six',len(six),'seven',len(seven),'shadows',len(reduced),'exceptions',sorted(six-reduced)[:4])
assert reduced<=six
def pack(rows):
    rows=sorted(rows)
    covers=[{(p,i) for p in row for i in range(13) if s&m[p]&(1<<i)} for s,row in rows]
    counts=Counter()
    best=[]
    def visit(start,used,chosen):
        nonlocal best
        counts[len(chosen)]+=1
        if len(chosen)>len(best):best=chosen
        for i in range(start,len(rows)):
            if covers[i].isdisjoint(used):visit(i+1,used|covers[i],chosen+[rows[i]])
    visit(0,set(),[])
    print(counts,best)
from hashlib import sha256
print(sha256(str(sorted(six)).encode()).hexdigest())
pack(six)
pack(six|seven)

from itertools import combinations
common=[set(map(int,x.split())) for x in (parent/'7475').read_text().splitlines()[:-1]]
mixed=sorted(six|seven)
def memberships(s,row):
    return {(p,i) for p in row for i in range(13) if s&m[p]&(1<<i)}
uses=[memberships(*r) for r in mixed]
def visit(start,used,miss,ids):
    yield ids,miss,{p for p,i in used if L>>i&1}
    for i in range(start,len(uses)):
        if used.isdisjoint(uses[i]):
            yield from visit(i+1,used|uses[i],miss+(mixed[i] in six),ids+[i])
choices=list(visit(0,set(),0,[]))
for k in range(2,6):
    counts=Counter()
    for pack0 in combinations(common,k):
        banned=set.union(*pack0)
        if sum(map(len,pack0))!=len(banned):continue
        good=Counter(len(ids) for ids,miss,sites in choices if miss<=k-2 and sites.isdisjoint(banned))
        counts[max(good)]+=1
    print(k,counts)
assert (len(six),len(seven),len(reduced))==(98,16,96)
runs=[x.split() for i in range(8) for x in (root/f's{i}.log').read_text().splitlines() if 'dim' in x]
assert len({int(row[0]) for row in runs})==len(runs)==28
assert sum(int(row[4]) for row in runs)==60631567
assert sum(int(row[6]) for row in runs)==3362532
