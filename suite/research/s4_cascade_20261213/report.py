"""Reconcile all matched inputs, print costs and chart coordinate counts."""
from collections import Counter
import csv
import lzma

def table(name):
    with lzma.open(f'../s4_{name}_20261213/results.csv.xz','rt') as f:
        return list(csv.DictReader(f))

def cutoff(r):
    return len(r['profile'].split(':'))-1

def total(rows,key):
    return sum(int(r[key]) for r in rows)

old=table('selector')
fixed=table('nested')
new=table('cascade')
assert len(old)==len(new)==len(fixed)==891
counts=Counter()
for x,y,r in zip(old,fixed,new,strict=True):
    assert all(x[k]==r[k]==y[k] for k in ('mask','t','dim','setup_mul','setup_add','setup_inv','inv'))
    assert cutoff(r)<=3
    counts[int(r['aux']),cutoff(r)]+=1
print('Counts',counts)
print('Selection rank adds',total(new,'h2')+2*total(new,'aux'))
print('Single substitution exclusions',sum(int(r['h1'])+int(r['h2'])>=int(r['dim'])>sum(map(int,x['plain'].split(':')[:5])) for x,r in zip(old,new)))
for group in [old,fixed,new]:
    print('Presentation', [total(group,k) for k in ('rows','cols','quot','mul','add','inv')])
    print('Including setup', [total(group,k)+total(group,'setup_'+k) for k in ('mul','add','inv')])
for ref in [old,fixed]:
    print('Transitions',Counter((cutoff(x),cutoff(r)) for x,r in zip(ref,new)))
    print('Regressions',[(r['mask'],r['t']) for x,r in zip(ref,new) if cutoff(x)<cutoff(r)])
    for k in ('rows','cols','quot','mul','add'):
        print(k,Counter((int(y[k])>int(x[k]))-(int(y[k])<int(x[k])) for x,y in zip(ref,new)))

regress=[r for y,r in zip(fixed,new) if cutoff(y)<cutoff(r)]
assert len(regress)==35
assert all(int(r['h1'])+int(r['aux'])<int(r['dim']) for r in regress)
print('Regressions by dimension and lower bound for cutoff two',
      Counter((int(r['dim']),int(r['dim'])-int(r['h1'])) for r in regress))
print('Rank defects raising minimum',sum(int(r['aux'])>0 and
      10+4*(int(r['aux'])-1)+(int(r['aux'])-1)*(int(r['aux'])-2)//2>=int(r['dim']) for r in new))
with open('regressions.csv','w') as f:
    print('mask,t,dim,h1,minimum_for_three,lower_bound_for_two',file=f)
    for r in regress:
        print(*(r[k] for k in ('mask','t','dim','h1','aux')),int(r['dim'])-int(r['h1']),sep=',',file=f)

with open('report.svg','w') as f:
    def label(x,y,value,size=16,weight=400):
        print(f'<text x="{x}" y="{y}" font-size="{size}" font-weight="{weight}">{value}</text>',file=f)
    print('<svg xmlns="http://www.w3.org/2000/svg" width="780" height="506" viewBox="0 0 780 506"><rect width="780" height="506" fill="#faf9f4"/><g fill="#172941" font-family="DejaVu Sans,sans-serif">',file=f)
    label(26,40,'Minimum auxiliaries for cutoff at most three',26,700)
    label(26,74,'891 inputs grouped by the least number of triangular quadratic coordinates')
    for i in range(8):
        y=104+39*i
        n=counts[i,2]+counts[i,3]
        color='#1e786c' if i<7 else '#b4502b'
        label(29,y+18,i,17,600)
        print(f'<rect x="65" y="{y}" width="{2.4*n}" height="24" fill="{color}"/>',file=f)
        label(77+2.4*n,y+18,n,16,600)
    label(26,445,'846 inputs need fewer than seven. The other 45 require all seven.',17,600)
    label(26,481,'Fixed width-11 panel over F₁₃  ·  #2815  ·  [pcc:unverified]',14)
    print('</g></svg>',file=f)
