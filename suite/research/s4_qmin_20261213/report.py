"""Join all fixed panel controls and compare arithmetic."""
import csv
import lzma
from collections import Counter

def read(path):
    with lzma.open(path,'rt') as f:
        return list(csv.DictReader(f))

def control(name,what='results'):
    return read(f'../s4_{name}_20261213/{what}.csv.xz')

def total(rows,key):
    return sum(int(r[key]) for r in rows)

base=control('frontier')
prev=control('macaulay')
fixed=control('nine')[1::2]
ref=control('nine','ranks')[1::2]
old=control('selector')
rows=read('results.csv.xz')
checks=read('ranks.csv.xz')
with open('initial.csv') as f:
    trials=list(csv.DictReader(f))
assert len(rows)==891
types=Counter()
counts=Counter()
adds=flags=0
exceptions=[]
for b,p,x,y,s,r,c,t in zip(base,prev,fixed,ref,old,rows,checks,trials,strict=True):
    assert all(all(z[k]==r[k] for k in ('mask','t')) for z in (b,p,x,y,s,c,t))
    assert all(b[k]==x[k]==r[k] for k in ('dim','setup_mul','setup_add','setup_inv'))
    assert x['graph']==y['graph']=='simple'
    assert y['dreg']==p['dreg']
    a=int(r['h1'])
    n=int(r['dim'])
    k=int(r['aux'])
    initial=int(r['base'])
    assert initial==int(t['lower'])
    assert (t['seed']=='999')==(initial<k)
    assert int(r['rows'])==int(c['linear'])+int(c['quadratic'])
    assert int(c['dreg'])==len(r['profile'].split(':'))-1
    plain=list(map(int,s['plain'].split(':')))
    assert a==sum(plain[:2])
    zero=3*n<=a*(a+1)
    adds+=a+(sum(plain[2:3]) if zero else 0)
    flags+=4+6*zero
    counts[k]+=1
    if initial<k:
        exceptions.append((r['mask'],r['t'],c['loss'],p['cubic'],c['forced'],p['syz']))
        types[n,c['loss'],c['forced']]+=1
        if initial==2:
            assert p['cubic']==c['loss'] and p['syz']==c['forced']
print('Minimum counts',sorted(counts.items()))
print('Restrictions',types)
print('Selection',flags,adds)
print('Transitions',Counter((p['dreg'],c['dreg']) for p,c in zip(prev,checks)))
print('Dimension by new cutoff',Counter((r['dim'],c['dreg']) for r,c in zip(rows,checks) if int(c['dreg'])==2))
print('Linear, quadratic',total(checks,'linear'),total(checks,'quadratic'))
print('Columns',total(rows,'cols'),total(rows,'quot'))
print('Equations',*(total(g,'rows') for g in (prev,fixed,rows)))
for key in ('mul','add','inv'):
    cost=[total(prev,key)+total(base,key),total(fixed,key),total(rows,key)]
    print(key,cost,[v+total(base,'setup_'+key) for v in cost])
for group in (prev,fixed):
    for key in ('mul','rows'):
        diff=[int(r[key])-int(g[key])-(int(b[key]) if group is prev and key=='mul' else 0) for b,g,r in zip(base,group,rows)]
        print(key,Counter((x>0)-(x<0) for x in diff))
print('Cases that cannot retain 2 at minimum',sum(p['dreg']=='2' and int(r['h1'])+int(r['aux'])<int(r['dim']) for p,r in zip(prev,rows)))

with open('report.svg','w') as f:
    def label(x,y,value,size=16,weight=400):
        print(f'<text x="{x}" y="{y}" font-size="{size}" font-weight="{weight}">{value}</text>',file=f)
    print('<svg xmlns="http://www.w3.org/2000/svg" width="790" height="520" viewBox="0 0 790 520"><rect width="790" height="520" fill="#faf9f4"/><g fill="#172941" font-family="DejaVu Sans,sans-serif">',file=f)
    label(26,40,'Minimum coordinates for quadratic generation',26,700)
    label(26,72,'891 inputs grouped by minimum auxiliary count for regularity at most three')
    for i in range(10):
        y=98+35*i
        label(30,y+18,i,16,600)
        width=counts[i]*2.86
        color='#23766a' if i<9 else '#a8532e'
        print(f'<rect x="68" y="{y}" width="{width}" height="24" fill="{color}"/>',file=f)
        label(79+width,y+18,counts[i],16,600)
    label(26,472,'Only 14 inputs need all nine coordinates.',18,600)
    label(26,500,'Fixed width-11 panel over F₁₃  ·  #2819  ·  [pcc:unverified]',14)
    print('</g></svg>',file=f)
