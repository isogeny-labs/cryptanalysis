"""Join independently audited prefix profiles and price the three policies."""
from collections import Counter
from math import comb
import csv
import lzma

def read(name,table='results'):
    with lzma.open(f'../s4_{name}_20261213/{table}.csv.xz','rt') as f:
        return list(csv.DictReader(f))

rows=read('selector')
keys=['rows','cols','quot','mul','add','inv']
policies={name:[] for name in ['Plain','Selected','Four']}
for r,p,a,b,f in zip(rows,read('symbolic'),read('adaptive','first'),read('double'),read('fourth'),strict=True):
    assert all(all(x[k]==r[k] for k in ('mask','t')) for x in (p,a,b,f))
    assert all(r[k]==f[k] for k in ('dim','setup_mul','setup_add','setup_inv'))
    assert r['plain']==p['plain']
    n=int(r['dim'])
    aux=int(r['aux'])
    h=list(map(int,p['plain'].split(':')))
    j=(len(h)-1)//2
    assert len(r['profile'].split(':'))==j+2
    assert int(r['integer_add'])==n+(1+aux)*j
    caps=[sum(comb(k,i)*sum(h[:j+1-i]) for i in range(min(k,j)+1)) for k in range(aux+1)]
    assert all(v<n for v in caps[:-1]) and n<=caps[-1]
    assert caps==list(map(int,r['caps'].split(':')))
    prefix=[(p,'plain','p'),(b,'one','o'),(b,'uu','s'),(f,'three','s'),(f,'four','f')]
    expected,field,tag=prefix[aux]
    assert r['profile']==expected[field]
    assert int(r['cols'])==comb(3+aux+j+1,3+aux)
    plain={k:int((a if k in ('mul','add') else p)['p_'+k]) for k in keys}
    selected={k:int(r[k]) for k in keys}
    fixed={k:int(f['f_'+k]) for k in keys}
    assert selected==(plain if aux==0 else {k:int(expected[tag+'_'+k]) for k in keys})
    policies['Plain'].append(plain)
    policies['Selected'].append(selected)
    policies['Four'].append(fixed)
assert len(rows)==891
print('Prefixes',Counter(r['aux'] for r in rows))
setup=[sum(int(r['setup_'+k]) for r in rows) for k in keys[3:]]
print('Setup',setup,'integer adds',sum(int(r['integer_add']) for r in rows))
for name,group in policies.items():
    t=[sum(x[k] for x in group) for k in keys]
    print(name,t,[a+b for a,b in zip(t[3:],setup)])
for name in ['Plain','Four']:
    for k in ['mul','cols','quot','rows']:
        diffs=[x[k]-y[k] for x,y in zip(policies['Selected'],policies[name])]
        print(name,k,Counter((v>0)-(v<0) for v in diffs))

counts=Counter((int(r['aux']),len(r['profile'].split(':'))-1) for r in rows)
colors={2:'#9e4b21',3:'#187768',4:'#34518b'}
with open('report.svg','w') as out:
    def label(x,y,value,size=16,bold=400):
        print(f'<text x="{x}" y="{y}" font-size="{size}" font-weight="{bold}">{value}</text>',file=out)
    print('<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 780 408" width="780" height="408"><rect width="780" height="408" fill="#faf9f4"/><g fill="#172941" font-family="DejaVu Sans,sans-serif">',file=out)
    label(26,40,'Minimum quadratic coordinates per input',26,700)
    label(26,72,'891 inputs grouped by the smallest attainable cutoff')
    for i,c in enumerate(colors):
        x=26+230*i
        print(f'<rect x="{x}" y="97" width="15" height="15" fill="{colors[c]}"/>',file=out)
        label(x+23,110,f'Cutoff {c}  ·  {sum(counts[k,c] for k in range(5))} inputs',15)
    for k,title in enumerate(['0   Plain','1   Add z','2   Add u²','3   Add r²','4   Add uv']):
        y=140+k*44
        label(26,y+19,title,16,600)
        x=155
        for c,color in colors.items():
            w=counts[k,c]*1.3
            print(f'<rect x="{x}" y="{y}" width="{w}" height="26" fill="{color}"/>',file=out)
            x+=w
        label(x+10,y+19,sum(counts[k,c] for c in colors),17,700)
    label(26,387,'Each row retains the previous coordinates.  ·  #2813  ·  [pcc:unverified]',14)
    print('</g></svg>',file=out)
print(counts)
