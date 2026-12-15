"""Join verified budget certificates and compare matched arithmetic."""
import csv
import lzma
from collections import Counter

def read(path):
    with lzma.open(path,'rt') as f:
        return list(csv.DictReader(f))
def table(name):
    return read(f'../s4_{name}_20261213/results.csv.xz')
def cutoff(r):
    return len(r['profile'].split(':'))-1
def total(group,k):
    return sum(int(r[k]) for r in group)
fixed=table('nested')
small=table('cascade')
new=table('frontier')
for x,y,r in zip(fixed,small,new,strict=True):
    assert all(x[k]==y[k]==r[k] for k in ('mask','t','dim','setup_mul','setup_add','setup_inv','inv'))
    assert cutoff(r)<=min(cutoff(x),cutoff(y))
    if cutoff(r)==3:
        assert all(y[k]==r[k] for k in ('aux','profile','rows','cols','quot','mul','add','inv'))
for group in (fixed,small,new):
    print('Presentation', [total(group,k) for k in ('rows','cols','quot','mul','add','inv')])
    print('Including setup', [total(group,k)+total(group,'setup_'+k) for k in ('mul','add','inv')])
    print('Transitions',Counter((cutoff(x),cutoff(y)) for x,y in zip(group,new)))
print('Size',Counter(r['aux'] for r in new))
front=read('frontier.csv.xz')
assert len(front)==8*len(new)==7128
counts=[]
for k in range(8):
    rows=front[k::8]
    for x,r in zip(rows,new):
        assert all(x[key]==r[key] for key in ('mask','t'))
        assert int(x['budget'])==k>=int(x['size'])
        assert int(x['prev_bound'])<int(r['dim'])==sum(map(int,x['profile'].split(':')))
        assert int(x['cutoff'])==cutoff(x)
        if k==7:
            assert x['profile']==r['profile'] and x['size']==r['aux']
    counts.append(Counter(cutoff(x) for x in rows))
    print(k,counts[-1])
print('Depth', Counter(r['depth'] for r in front[::8]))

colors=['#26645b','#337875','#477b97','#5266a0','#795387','#a45235']
with open('report.svg','w') as f:
    def label(x,y,value,size=16,weight=400):
        print(f'<text x="{x}" y="{y}" font-size="{size}" font-weight="{weight}">{value}</text>',file=f)
    print('<svg xmlns="http://www.w3.org/2000/svg" width="830" height="520" viewBox="0 0 830 520"><rect width="830" height="520" fill="#faf9f4"/><g fill="#172941" font-family="DejaVu Sans,sans-serif">',file=f)
    label(26,40,'Best cutoff by coordinate budget',26,700)
    label(26,72,'Each row covers the same 891 finite algebras. Lower cutoffs are better.')
    label(26,111,'Budget',16,600)
    for i,color in enumerate(colors):
        x=122+111*i
        label(x,111,f'Cutoff {2+i}',16,600)
        for k,c in enumerate(counts):
            y=128+40*k
            if i==0: label(50,y+23,k,17,600)
            n=c[2+i]
            print(f'<rect x="{x-6}" y="{y}" width="98" height="34" fill="{color}" fill-opacity="{(n/891)**0.5:.3f}"/>',file=f)
            text_color='white' if n>280 else '#172941'
            print(f'<text x="{x+43}" y="{y+23}" text-anchor="middle" fill="{text_color}" font-weight="600">{n or "–"}</text>',file=f)
    label(26,485,'Fixed width-11 panel over F₁₃  ·  Zero entries shown as dashes  ·  #2816  ·  [pcc:unverified]',14)
    print('</g></svg>',file=f)
