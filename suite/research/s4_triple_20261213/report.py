"""Check joins, counterexample masks, Hilbert counts and costs."""
from collections import Counter
from math import comb
import csv
import lzma

def read(path):
    with lzma.open(path,'rt') as f:
        return list(csv.DictReader(f))

classes=read('search.csv.xz')
rows=read('results.csv.xz')
old=read('../s4_double_20261213/results.csv.xz')
assert len(rows)==len(old)==891
pairs=Counter()
eligible=[]
for r,b in zip(rows,old):
    assert all(r[k]==b[k] for k in ('mask','t','dim','setup_mul','setup_add','setup_inv'))
    assert r['two']==b['uu']
    for k in ('rows','cols','quot','mul','add','inv'):
        assert r['t_'+k]==b['s_'+k]
    d,e=[len(r[x].split(':'))-1 for x in ('two','three')]
    pairs[d,e]+=1
    if d!=e:
        eligible.append((r['mask'],r['t'],e))
    for k,j,n in [('t',d,5),('s',e,6)]:
        assert int(r[k+'_cols'])==comb(n+j,n)
        assert int(r[k+'_quot'])==sum((-1)**i*comb(n-3,i)*comb(j-2*i+n,n)
            for i in range(n-2) if j>=2*i)
        assert int(r[k+'_inv'])==int(r['dim'])
print('Paired',pairs)
assert len(eligible)==126
seen=set()
totals=Counter()
winners=Counter()
for r in classes:
    q=tuple(int(r[k]) for k in ('rr','uv','ur','vr'))
    assert q not in seen and next(v for v in q if v)==1 and all(0<=v<13 for v in q)
    seen.add(q)
    bits=int(r['failures'],16)
    assert bits<2**126
    misses=Counter(e for i,(_,_,e) in enumerate(eligible) if bits>>i&1)
    assert misses[3]==int(r['miss3']) and misses[4]==int(r['miss4'])
    totals[bool(q[0] or q[3]),not bits]+=1
    if not bits:
        winners[sum(bool(x) for x in q)]+=1
assert len(seen)==2380
print('Class totals',totals,'winner supports',winners)
def total(k,group=rows):
    return sum(int(r[k]) for r in group)
print('Shared',*(total('setup_'+k) for k in ('mul','add','inv')))
for k in 'ts':
    print(k,*(total(k+'_'+x) for x in ('rows','cols','quot','mul','add','inv')),
          total('setup_mul')+total(k+'_mul'))
for k in ['rows','mul','cols','quot']:
    diff=[int(r['s_'+k])-int(r['t_'+k]) for r in rows]
    print(k,Counter((v>0)-(v<0) for v in diff))
for d,e in sorted(pairs):
    group=[r for r in rows if (len(r['two'].split(':'))-1,len(r['three'].split(':'))-1)==(d,e)]
    print(d,e,len(group),*(total(k+'_mul',group) for k in 'ts'), sum(int(x['s_mul'])<int(x['t_mul']) for x in group))
parts = ['<svg xmlns="http://www.w3.org/2000/svg" width="807" height="355" font-family="DejaVu Sans" fill="#183048">',
         '<rect width="100%" height="100%" fill="#f5f8fb"/>']
def label(x,y,s,size=15):
    parts.append(f'<text x="{x}" y="{y}" font-size="{size}">{s}</text>')
label(24,37,'Adding r² brings every cutoff to four or below',25)
label(24,67,'The 76 cases at five move to four. Another 50 move from four to three.')
for j,title in enumerate(['Two coordinates','Three coordinates']):
    x=152+225*j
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
label(24,342,'S₄   •   891 inputs over F₁₃   •   PR #2810   •   [pcc:unverified]',14)
with open('report.svg','w') as f:
    print(*parts,'</svg>',sep='\n',file=f)

plain=read('../s4_symbolic_20261213/results.csv.xz')
assert len(plain)==len(rows)
extra=[]
for r,p in zip(rows,plain):
    assert (r['mask'],r['t'],r['dim'])==(p['mask'],p['t'],p['dim'])
    d=len(p['plain'].split(':'))-1
    g=len(r['three'].split(':'))-1
    bound=1+d//2
    if g>bound:
        assert (d,g)==(5,4) and int(r['dim'])>25
        extra.append(int(r['dim']))
    else:
        assert g==bound
assert len(extra)==11
print('Extra dimension certificates', Counter(extra))
assert sum(int(r['dim'])>44 for r in rows)==76
assert all(int(r['miss4'])==0 for r in classes)
