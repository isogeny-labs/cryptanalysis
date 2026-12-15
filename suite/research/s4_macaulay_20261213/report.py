"""Join the uneliminated ranks, reduced systems and pinned parent costs."""
from collections import Counter
import csv
import lzma

def read(path):
    with lzma.open(path,'rt') as f:
        return list(csv.DictReader(f))

parent=read('../s4_frontier_20261213/results.csv.xz')
out=read('results.csv.xz')
ranks=read('ranks.csv.xz')
assert len(parent)==len(out)==len(ranks)==891
groups=Counter()
for x,y,z in zip(parent,out,ranks,strict=True):
    assert all(x[k]==y[k]==z[k] for k in ('mask','t'))
    a,b=({k:int(v) for k,v in r.items()} for r in (y,z))
    assert a['linear']==b['deg1'] and a['quadratic']==b['deg2']-b['low2']
    assert a['cubic']==b['deg3']-b['low3'] and b['deg3']==b['columns3']
    assert a['cubic']+a['products']==a['cubic_space']+a['syz']
    assert a['dreg']==len(x['profile'].split(':'))-1
    assert int(x['rows'])-a['rows']==a['old_cubic']-a['cubic']>=0
    if a['cubic']==0:
        groups['no cubic']+=1
    elif a['products']>=a['cubic_space']:
        groups['syzygies force cubics']+=1
    elif a['syz']:
        groups['shortfall with syzygies']+=1
    else:
        groups['shortfall only']+=1
def total(t,k):
    return sum(int(x[k]) for x in t)
print(groups)
print('Degrees',Counter(r['dreg'] for r in out))
for key in ('linear','quadratic','products','rank','syz','cubic','old_cubic','rows'):
    print(key,total(out,key))
print('Reduced cubic range',min(int(x['cubic']) for x in out if int(x['cubic'])),max(int(x['cubic']) for x in out))
print('Cases saving rows',sum(int(x['old_cubic'])>int(x['cubic']) for x in out))
for k in ('mul','add','inv'):
    base=total(parent,k)
    setup=total(parent,'setup_'+k)
    extra=total(out,k)
    print(k,base,extra,base+extra,base+setup,base+setup+extra)

with open('report.svg','w') as f:
    def label(x,y,value,size=16,weight=400):
        print(f'<text x="{x}" y="{y}" font-size="{size}" font-weight="{weight}">{value}</text>',file=f)
    print('<svg xmlns="http://www.w3.org/2000/svg" width="825" height="444" viewBox="0 0 825 444"><rect width="825" height="444" fill="#faf9f4"/><g fill="#172941" font-family="DejaVu Sans,sans-serif">',file=f)
    label(26,42,'Which systems need cubic generators?',26,700)
    label(26,75,'891 filtered presentations grouped by the rank of the quadratic multiples')
    for i,(key,title) in enumerate([('no cubic','Degrees one and two suffice'),('shortfall only','Too few products, independent'),('shortfall with syzygies','Too few products, dependent'),('syzygies force cubics','Enough products, dependent')]):
        n=groups[key]
        y=110+48*i
        label(26,y+20,title,16)
        color=['#197667','#426699','#426699','#b4512c'][i]
        print(f'<rect x="315" y="{y}" width="{n*0.52}" height="26" fill="{color}"/>',file=f)
        label(325+n*0.52,y+20,n,17,700)
    label(26,337,'The eight exceptions to counting products',20,700)
    label(26,368,'Even with at least 35 products for 35 monomials, their rank is only 27 or 31.')
    label(26,416,'Fixed width-11 panel over F₁₃  ·  #2817  ·  [pcc:unverified]',14)
    print('</g></svg>',file=f)
