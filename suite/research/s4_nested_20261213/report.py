"""Match #2813 by identifier and print presentation and full costs."""
from collections import Counter
import csv
import lzma

def table(path):
    with lzma.open(path,'rt') as f:
        return list(csv.DictReader(f))

old=table('../s4_selector_20261213/results.csv.xz')
new=table('results.csv.xz')
assert len(old)==len(new)==891
def cutoff(r):
    return len(r['profile'].split(':'))-1
def total(rows,key):
    return sum(int(r[key]) for r in rows)
pairs=Counter()
for x,y in zip(old,new,strict=True):
    assert all(x[k]==y[k] for k in ('mask','t','dim','setup_mul','setup_add','setup_inv','inv'))
    assert int(y['inv'])==int(y['dim'])
    assert cutoff(y)<=min(3,cutoff(x))
    assert int(y['cols'])==[0,0,66,286][cutoff(y)]
    pairs[cutoff(x),cutoff(y)]+=1
    if y['dim']=='54': print(y)
print('Cutoffs',pairs)
for group in [old,new]:
    print('Presentation', [total(group,k) for k in ('rows','cols','quot','mul','add','inv')])
    print('Including setup', [total(group,k)+total(group,'setup_'+k) for k in ('mul','add','inv')])
for k in ('rows','cols','quot','mul','add'):
    print(k,Counter((int(y[k])>int(x[k]))-(int(y[k])<int(x[k])) for x,y in zip(old,new)))

with open('report.svg','w') as f:
    def label(x,y,value,size=16,weight=400):
        print(f'<text x="{x}" y="{y}" font-size="{size}" font-weight="{weight}">{value}</text>',file=f)
    print('<svg xmlns="http://www.w3.org/2000/svg" width="810" height="410" viewBox="0 0 810 410"><rect width="810" height="410" fill="#faf9f4"/><g fill="#172941" font-family="DejaVu Sans,sans-serif">',file=f)
    label(26,40,'Nested quadratics bring every cutoff to three or less',25,700)
    colors={2:'#197667',3:'#4570a5',4:'#ba532b'}
    for d,color in colors.items():
        x=26+(d-2)*160
        print(f'<rect x="{x}" y="66" width="15" height="15" fill="{color}"/>',file=f)
        label(x+23,79,f'Cutoff {d}')
    label(522,79,'Inputs at cutoffs 2 / 3 / 4',15,600)
    for i,(name,group) in enumerate([('Selected',old),('Nested',new)]):
        x=134
        y=100+52*i
        label(26,y+23,name,17,600)
        counts=Counter(map(cutoff,group))
        for d,color in colors.items():
            width=counts[d]*475/891
            print(f'<rect x="{x}" y="{y}" width="{width}" height="32" fill="{color}"/>',file=f)
            x+=width
        label(630,y+22,' / '.join(str(counts[d]) for d in colors))
    label(26,240,'Cost of the lower cutoff across 891 inputs',21,700)
    for i,(metric,k) in enumerate([('Raw columns','cols'),('After graph heads','quot'),('Presentation products','mul')]):
        label(26,278+32*i,metric)
        label(299,278+32*i,f'{total(old,k):,}   →   {total(new,k):,}',17,600)
        label(657,278+32*i,f'{total(new,k)/total(old,k):.2f}×',17,600)
    label(26,388,'Fixed width-11 panel over F₁₃  ·  #2813 versus #2814  ·  [pcc:unverified]',14)
    print('</g></svg>',file=f)
