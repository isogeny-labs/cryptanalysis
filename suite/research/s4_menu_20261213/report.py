"""Summarize fixed choices and both fallback policies from the audited rows."""
import csv
import lzma
from collections import Counter

def read(path):
    with lzma.open(path, 'rt') as f:
        return list(csv.DictReader(f))

rows = read('results.csv.xz')
prior = read('../s4_graph_20261213/results.csv.xz')
assert len(rows) == 1782 and len(prior) == 8910
pairs = list(zip(rows[::2], rows[1::2]))
for i, (v, r) in enumerate(pairs):
    for k, row in enumerate((v,r), 2):
        ref = prior[10*i+k]
        assert all(row[x] == ref[x] for x in ('mask','t','form','cutoff','profile'))
        assert row['cols'] == ref['through'] and row['quotient'] == ref['q_through']
        assert int(row['n']) == sum(map(int,row['profile'].split(':')))
        assert row['opt'] == min(v['cutoff'], r['cutoff'])
print('Optimum',Counter(v['opt'] for v,r in pairs))
print('Pair',Counter((v['cutoff']==v['opt'],r['cutoff']==r['opt']) for v,r in pairs))
for name, selected in [
    ('v only',rows[::2]),('r only',rows[1::2]),
    ('v first',[v if v['cutoff']==v['opt'] else r for v,r in pairs]),
    ('r first',[r if r['cutoff']==r['opt'] else v for v,r in pairs]),
    ('both',rows)
]:
    print(name, *(sum(int(row[key]) for row in selected)
                  for key in ['cols','quotient','mul','sub','inv']))
for i,(v,r) in enumerate(pairs):
    if v['opt'] != v['bound']:
        print(v['mask'],v['profile'],r['profile'])
for a,b in [(rows[::2],rows[1::2]),(rows[1::2],rows[::2])]:
    probes = [x for x,y in zip(a,b) if x['opt']!=x['cutoff']]
    print('Extra rejected checks',len(probes),sum(int(x['mul']) for x in probes))

parts = ['<svg xmlns="http://www.w3.org/2000/svg" width="760" height="320" font-family="DejaVu Sans" fill="#183048">',
         '<rect width="100%" height="100%" fill="#f5f8fb"/>']
def label(x,y,s,size=15):
    parts.append(f'<text x="{x}" y="{y}" font-size="{size}">{s}</text>')
label(24,36,'Two square coordinates cover the panel',24)
label(24,66,'Cases by optimal cutoff and which choices attain it')
colors = ['#2061a1','#158071','#d78a22']
for j,name in enumerate(['v² only','Both choices','r² only']):
    x = 135+170*j
    parts.append(f'<rect x="{x}" y="87" width="14" height="14" fill="{colors[j]}"/>')
    label(x+21,100,name)
for d in range(2,6):
    y = 130+36*(d-2)
    label(24,y,f'Cutoff {d}')
    which = Counter((v['cutoff']!=v['opt']) * 2 + (v['cutoff']==r['cutoff'])
                    for v,r in pairs if v['opt']==str(d))
    x = 135
    for j,color in enumerate(colors):
        w = which[j]*1.1
        parts.append(f'<rect x="{x}" y="{y-16}" width="{w}" height="21" fill="{color}"/>')
        x += w
    label(629,y,' / '.join(str(which[k]) for k in range(3)))
label(24,280,'Counts at right follow the legend order. Each input uses only one coordinate.',14)
label(24,304,'S₄  •  PR #2805  •  [pcc:unverified]',13)
with open('report.svg','w') as f:
    print(*parts,'</svg>',sep='\n',file=f)
