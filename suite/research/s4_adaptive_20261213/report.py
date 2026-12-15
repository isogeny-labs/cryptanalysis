"""Audit joins and summarize measured field operations."""
from collections import Counter
import csv
import lzma

def read(path):
    with lzma.open(path, 'rt') as f:
        return list(csv.DictReader(f))
def key(r):
    return r['mask'], r['t']
def total(rows,k):
    return sum(int(x[k]) for x in rows)

base = read('../s4_symbolic_20261213/results.csv.xz')
modes = ['raw','last','first','low']
runs = [r for block in zip(*(read(name+".csv.xz") for name in modes),strict=True) for r in block]
assert len(runs)==4*len(base)==3564
results = []
for index,name in enumerate(modes):
    group = runs[index::4]
    for r,b,ref in zip(group,base,runs[::4]):
        assert key(r)==key(b) and r['mode']==name and int(r['rank'])==int(b['image_inv'])
        assert all(r[k]==ref[k] for k in ('tried','skipped','degree'))
        assert int(r['tried'])+int(r['skipped'])<=286
        r['mul'] = sum(int(r[k]) for k in ('step_mul','elim_mul','conv_mul'))
        r['add'] = sum(int(r[k]) for k in ('step_mul','elim_add','conv_add'))
        r['inv'] = int(r['rank'])*(1+(name=='low'))
        r['plain'] = r['mul']+int(r['p_mul'])+int(b['grid_mul'])
        r['graph'] = r['mul']+int(r['g_mul'])+int(b['grid_mul'])
        if name=='raw':
            assert all(r[k]==b[k] for k in ('p_mul','p_add','g_mul','g_add'))
    print(name, *(total(group,k) for k in ('step_mul','elim_mul','conv_mul','mul','add','inv','plain','graph')))
    for k in ('mul','plain','graph'):
        def delta(r,b):
            if k=='mul':
                return r[k]-int(b['image_mul'])
            return r[k]-int(b['grid_mul'])-int(b['image_mul'])-int(b[k[0]+'_mul'])
        diffs=[delta(r,b) for r,b in zip(group,base)]
        print(k, Counter((x>0)-(x<0) for x in diffs),min(diffs),max(diffs))
    results.append(group)
print('Baseline',*(total(base,k) for k in ('image_mul','image_add','image_inv')))
print('Degrees',Counter(r['degree'] for r in results[0]),'tried',total(results[0],'tried'),'skipped',total(results[0],'skipped'))
print('Best',Counter(min(modes,key=lambda name:g[modes.index(name)]['mul']) for g in zip(*results)))
assert all(int(a['mul']) < min(int(x['mul']) for x in (b,c,d))
           for b,c,a,d in zip(*results))
print('Worst reverse loss',max((r['mul']-int(b['image_mul']),key(r)) for r,b in zip(results[3],base)))
for name,group in zip(modes,results):
    print(name,'plain and graph stage',total(group,'p_mul'),total(group,'g_mul'))
    print('no skips',sum(int(r['skipped'])==0 for r in group))
parts = ['<svg xmlns="http://www.w3.org/2000/svg" width="810" height="364" font-family="DejaVu Sans" fill="#183048">',
         '<rect width="100%" height="100%" fill="#f5f8fb"/>']
def label(x,y,s,size=15):
    parts.append(f'<text x="{x}" y="{y}" font-size="{size}">{s}</text>')
label(24,37,'Reusing reduced rows cuts image setup costs',25)
label(24,65,'Field products across 891 inputs, in billions')
colors = ['#137968','#315a92','#c58824','#8593a4']
for j,title in enumerate(['Grid steps','Elimination','Conversion','Baseline total']):
    x = 185+144*j
    parts.append(f'<rect x="{x}" y="88" width="14" height="14" fill="{colors[j]}"/>')
    label(x+20,100,title,14)
bars = [[0,0,0,total(base,'image_mul')]]+[[total(g,k) for k in ('step_mul','elim_mul','conv_mul')] for g in results]
for j,(name,bar) in enumerate(zip(['Original','Pruning only','Last parent','First parent','Reversed pivots'],bars)):
    y = 141+41*j
    label(24,y,name,16)
    x=185
    for color,n in zip(colors,bar):
        w=n/1e7
        parts.append(f'<rect x="{x}" y="{y-18}" width="{w}" height="25" fill="{color}"/>')
        x+=w
    label(x+10,y,f'{sum(bar)/1e9:.3f}')
label(24,345,'S₄  •  PR #2808  •  Excludes initial grid elimination and the two basis constructions.  [pcc:unverified]',14)
with open('report.svg','w') as out:
    print(*parts,'</svg>',sep='\n',file=out)
