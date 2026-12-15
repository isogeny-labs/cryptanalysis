"""Audit the matched one- and two-coordinate cost tables."""
from collections import Counter
import lzma
import csv
from math import comb

def read(path):
    with lzma.open(path,'rt') as f:
        return list(csv.DictReader(f))

rows = read('results.csv.xz')
old = read('../s4_symbolic_20261213/results.csv.xz')
first = read('../s4_adaptive_20261213/first.csv.xz')
assert len(rows) == len(old) == len(first) == 891
pairs=Counter()
for r,b,a in zip(rows,old,first):
    for key in ('mask','t'):
        assert r[key] == b[key] == a[key]
    assert r['one'] == b['graph']
    for key in ('mul','add'):
        assert r['o_'+key] == a['g_'+key]
        assert int(r['setup_'+key]) == int(b['grid_'+key])+int(a['step_mul'])+int(a['elim_'+key])
    assert int(r['setup_inv']) == 78+int(a['rank'])
    for name,k in [('one','o'),('uv','t'),('uu','s')]:
        p=list(map(int,r[name].split(':')))
        d=len(p)-1
        assert p.index(0)==d and sum(p)==int(r['dim'])==int(r[k+'_inv'])
        v=4 if k=='o' else 5
        assert int(r[k+'_cols'])==comb(v+d,v)
        # Coefficients through d in (1+x)^(v-3)/(1-x)^3.
        assert int(r[k+'_quot'])==sum(comb(v-3,i)*comb(d+3-i,3) for i in range(v-2))
    assert len(r['uv'].split(':'))==len(r['uu'].split(':'))
    pairs[len(r['one'].split(':'))-1,len(r['uv'].split(':'))-1]+=1
print('Cutoffs',pairs)
def total(k):
    return sum(int(r[k]) for r in rows)
print('Shared',*(total('setup_'+x) for x in ('mul','add','inv')))
for k in 'ots':
    print(k,*(total(k+'_'+x) for x in ('rows','cols','quot','mul','add','inv')),
          total('setup_mul')+total(k+'_mul'))
for x,y in [('t','o'),('s','o'),('t','s')]:
    for k in ['mul','rows','cols','quot']:
        diff=[int(r[x+'_'+k])-int(r[y+'_'+k]) for r in rows]
        print(x,y,k,Counter((v>0)-(v<0) for v in diff))
parts = ['<svg xmlns="http://www.w3.org/2000/svg" width="805" height="357" font-family="DejaVu Sans" fill="#183048">',
         '<rect width="100%" height="100%" fill="#f5f8fb"/>']
def label(x,y,s,size=15):
    parts.append(f'<text x="{x}" y="{y}" font-size="{size}">{s}</text>')
label(24,37,'Two quadratic coordinates move 339 cases from 5 to 4',24)
label(24,66,'Both uv and u² attain the same optimal cutoff distribution.')
for j,title in enumerate(['One coordinate','Two coordinates']):
    x=152+210*j
    parts.append(f'<rect x="{x}" y="88" width="14" height="14" fill="{["#416799","#007865"][j]}"/>')
    label(x+20,100,title)
for d in range(2,6):
    y=137+(d-2)*51
    label(24,y+7,f'Cutoff {d}',17)
    for j,color in enumerate(['#416799','#007865']):
        n=sum(n for pair,n in pairs.items() if pair[j]==d)
        w=n*0.72
        parts.append(f'<rect x="152" y="{y-15+19*j}" width="{w}" height="16" fill="{color}"/>')
        label(159+w,y-2+19*j,str(n),14)
label(24,342,'S₄   •   891 inputs over F₁₃   •   PR #2809   •   [pcc:unverified]',14)
with open('report.svg','w') as f:
    print(*parts,'</svg>',sep='\n',file=f)
improved=[r for r in rows if len(r['one'].split(':'))>len(r['uu'].split(':'))]
for k in 'ots':
    print('339 cases',k,sum(int(r[k+'_mul']) for r in improved),
          sum(int(r[k+'_mul'])<int(r['o_mul']) for r in improved))
