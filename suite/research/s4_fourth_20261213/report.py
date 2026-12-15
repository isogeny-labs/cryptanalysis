"""Audit the four-coordinate profile and the normalized rank table."""
from collections import Counter
from math import comb
import csv
import lzma

def read(path):
    with lzma.open(path,'rt') as f:
        return list(csv.DictReader(f))

rows=read('results.csv.xz')
old=read('../s4_triple_20261213/results.csv.xz')
plain=read('../s4_symbolic_20261213/results.csv.xz')
assert len(rows)==len(old)==len(plain)==891
pairs=Counter()
dims={}
for r,b,p in zip(rows,old,plain):
    assert all(r[k]==b[k] for k in ('mask','t','dim','setup_mul','setup_add','setup_inv',
                                    'three','s_mul','s_add','s_inv','s_rows','s_cols','s_quot'))
    assert all(r[k]==p[k] for k in ('mask','t','dim'))
    d,e=[len(r[x].split(':'))-1 for x in ('three','four')]
    assert e==1+(len(p['plain'].split(':'))-1)//2
    pairs[d,e]+=1
    if d!=e:
        dims[f"m{r['mask']}_t{r['t']}"]=int(r['dim'])
    for k,j,n in [('s',d,6),('f',e,7)]:
        assert int(r[k+'_cols'])==comb(n+j,n)
        # Three squares give (1+x)^3. The extra head removes one
        # dimension in degree two and kills the remaining cubic.
        h=[1,3,3,1] if n==6 else [1,3,2]
        assert int(r[k+'_quot'])==sum(a*comb(n-3+j-i,n-3) for i,a in enumerate(h) if i<=j)
        assert int(r[k+'_inv'])==int(r['dim'])
print('Paired',pairs)
assert len(dims)==11 and min(dims.values())>25
seen=set()
winners=Counter()
distribution=Counter()
with open('search.csv') as f:
    table=csv.DictReader(f)
    assert list(dims)==table.fieldnames[4:]
    for row in table:
        q=tuple(int(row[k]) for k in ('uv','ur','vr'))
        assert q not in seen and next(v for v in q if v)==1 and all(0<=v<13 for v in q)
        seen.add(q)
        a,b,c=q
        ambient=29 if sum(bool(v) for v in (a,(b-3*a)%13,c))==1 else 30
        assert int(row['ambient'])==ambient
        assert all(25<=int(row[k])<=min(n,ambient) for k,n in dims.items())
        misses=sum(int(row[k])!=n for k,n in dims.items())
        distribution[misses]+=1
        if not misses:
            winners[sum(bool(v) for v in q)]+=1
            if sum(winners.values())==1:
                assert q==(1,0,0)
assert len(seen)==183
print('Misses',distribution,'winner supports',winners)
def total(k,group=rows):
    return sum(int(r[k]) for r in group)
print('Shared',*(total('setup_'+k) for k in ('mul','add','inv')))
for k in 'sf':
    print(k,*(total(k+'_'+x) for x in ('rows','cols','quot','mul','add','inv')),
          total('setup_mul')+total(k+'_mul'))
for k in ['rows','mul','cols','quot']:
    diff=[int(r['f_'+k])-int(r['s_'+k]) for r in rows]
    print(k,Counter((v>0)-(v<0) for v in diff))
for d,e in sorted(pairs):
    group=[r for r in rows if (len(r['three'].split(':'))-1,len(r['four'].split(':'))-1)==(d,e)]
    print(d,e,len(group),*(total(k+'_mul',group) for k in 'sf'),sum(int(x['f_mul'])<int(x['s_mul']) for x in group))

parts = ['<svg xmlns="http://www.w3.org/2000/svg" width="800" height="340" font-family="DejaVu Sans" fill="#183048">',
         '<rect width="100%" height="100%" fill="#f5f8fb"/>']
def label(x,y,s,size=15):
    parts.append(f'<text x="{x}" y="{y}" font-size="{size}">{s}</text>')
label(24,36,'147 of 183 extensions reach every target',25)
label(24,65,'Each square represents a normalized fourth quadratic. Color counts missed targets.')
with open('search.csv') as f:
    vals=list(csv.DictReader(f))
colors=['#007865','#5380a7','#c88324','#933d51']
for i,r in enumerate(vals):
    x=24+22*(i%31)
    y=90+22*(i//31)
    n=sum(int(r[k])!=v for k,v in dims.items())
    parts.append(f'<rect x="{x}" y="{y}" width="18" height="18" rx="2" fill="{colors[n]}"/>')
for j,color in enumerate(colors):
    x=24+j*185
    parts.append(f'<rect x="{x}" y="244" width="15" height="15" fill="{color}"/>')
    label(x+23,257,f'{j} missed ({distribution[j]} forms)',14)
label(24,294,'Ordered by number of nonzero coefficients, then lexicographically. The third square is uv.',14)
label(24,323,'S₄  •  PR #2811  •  [pcc:unverified]',13)
with open('report.svg','w') as out:
    print(*parts,'</svg>',sep='\n',file=out)
