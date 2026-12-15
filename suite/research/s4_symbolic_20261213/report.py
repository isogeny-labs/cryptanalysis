"""Audit panel joins, summarize field costs and draw paired cutoffs."""
import csv
import lzma
from collections import Counter
from math import comb

def read(path):
    with lzma.open(path, 'rt') as f:
        return list(csv.DictReader(f))

def key(r):
    return r['mask'], r['t']

rows = read('results.csv.xz')
plain = {key(r):r for r in read('../s4_graph_20261213/results.csv.xz')[::10]}
graph = {key(r):r for r in read('../s4_universal_20261213/results.csv.xz')}
assert len(rows) == len(plain) == len(graph) == len(set(map(key,rows))) == 891
def degree(r,name):
    gains = list(map(int,r[name].split(':')))
    assert sum(gains)==int(r['dim']) and gains.index(0)==len(gains)-1
    return len(gains)-1

for r in rows:
    for name,ref,n in [('plain',plain,3),('graph',graph,4)]:
        assert r[name] == ref[key(r)]['profile']
        d = degree(r,name)
        cols = comb(n+d,n)
        assert int(r[name[0]+'_cols']) == cols
        assert int(r[name[0]+'_quot']) == cols-(comb(2+d,4) if n==4 else 0)
        assert int(r[name[0]+'_inv']) == int(r['dim'])
    assert int(r['image_inv'])+int(r['dim'])==286
pairs = Counter((degree(r,'plain'),degree(r,'graph')) for r in rows)
print('Paired cutoffs',sorted(pairs.items()))
for k in ('rows','cols','quot','mul','add','inv'):
    a,b = [[int(r[name+'_'+k]) for r in rows] for name in ('p','g')]
    print(k,sum(a),sum(b),Counter((y>x)-(y<x) for x,y in zip(a,b)))
for k in ('mul','add','inv'):
    grid,img,p,g = [sum(int(r[name+'_'+k]) for r in rows) for name in ('grid','image','p','g')]
    print(k,grid,img,grid+img,grid+img+p,grid+img+g)
print('Example',rows[0])
parts = ['<svg xmlns="http://www.w3.org/2000/svg" width="780" height="380" font-family="DejaVu Sans" fill="#183048">',
         '<rect width="100%" height="100%" fill="#f5f8fb"/>']
def label(x,y,s,size=15):
    parts.append(f'<text x="{x}" y="{y}" font-size="{size}">{s}</text>')
label(24,36,'Cutoffs from coefficients alone',26)
label(24,64,'Each bar compares the same inputs across two presentations.')
for j,((p,g),n) in enumerate(sorted(pairs.items())):
    y = 101+31*j
    label(24,y,f'{p}  →  {g}',17)
    color = ['#788a9a','#366699','#007c72'][p-g]
    w = n*1.47
    parts.append(f'<rect x="113" y="{y-16}" width="{w}" height="20" fill="{color}"/>')
    label(122+w,y,str(n))
label(24,360,'Plain → graph   •   891 paired inputs   •   PR #2807   •   [pcc:unverified]',14)
with open('report.svg','w') as f:
    print(*parts,'</svg>',sep='\n',file=f)
