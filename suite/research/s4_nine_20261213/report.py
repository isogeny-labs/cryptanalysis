"""Match both audited systems to the #2817 presentation for each input."""
import csv
import lzma
from collections import Counter

def read(path):
    with lzma.open(path,'rt') as f:
        return list(csv.DictReader(f))

def total(rows,key):
    return sum(int(r[key]) for r in rows)

base=read('../s4_frontier_20261213/results.csv.xz')
prev=read('../s4_macaulay_20261213/results.csv.xz')
out=read('results.csv.xz')
ranks=read('ranks.csv.xz')
assert len(base)==len(prev)==891 and len(out)==len(ranks)==1782
for x,r in zip(out,ranks,strict=True):
    assert all(x[k]==r[k] for k in ('mask','t','graph'))
    assert int(x['rows'])==int(r['linear'])+int(r['quadratic'])
    assert int(r['rank3'])==364
    assert int(r['dreg'])==len(x['profile'].split(':'))-1
for i,name in enumerate(['seed','simple']):
    sys=out[i::2]
    checks=ranks[i::2]
    for a,b,c in zip(base,prev,sys,strict=True):
        assert all(a[k]==b[k]==c[k] for k in ('mask','t'))
        assert all(a[k]==c[k] for k in ('dim','setup_mul','setup_add','setup_inv'))
        assert name==c['graph']
    print(name,'linear,quadratic',total(checks,'linear'),total(checks,'quadratic'))
    print('transitions', Counter((b['dreg'],r['dreg']) for b,r in zip(prev,checks)))
    print('free variables', Counter(r['free'] for r in checks))
    print('total syzygies',total(checks,'syz'))
    print('products compared to #2817',Counter((int(c['mul'])<int(a['mul'])+int(b['mul'])) for a,b,c in zip(base,prev,sys)))
    print('rows',total(sys,'rows'))
    for k in ('mul','add','inv'):
        setup=total(base,'setup_'+k)
        prior=total(base,k)+total(prev,k)
        now=total(sys,k)
        print(k,prior,now,setup+prior,setup+now)
print('simplification wins',sum(int(x['mul'])<int(y['mul']) for x,y in zip(out[1::2],out[::2])))
print('simple dreg 2',[(r['mask'],r['t']) for r in ranks[1::2] if r['dreg']=='2'])

def compare(a,b):
    return (a>b)-(a<b)
changes=Counter(compare(int(y['mul']),int(x['mul'])+int(z['mul'])) for x,z,y in zip(base,prev,out[1::2]))
print('Simple vs prior',changes)
with open('report.svg','w') as f:
    def label(x,y,value,size=16,weight=400):
        print(f'<text x="{x}" y="{y}" font-size="{size}" font-weight="{weight}">{value}</text>',file=f)
    print('<svg xmlns="http://www.w3.org/2000/svg" width="800" height="506" viewBox="0 0 800 506"><rect width="800" height="506" fill="#faf9f4"/><g fill="#172941" font-family="DejaVu Sans,sans-serif">',file=f)
    label(26,40,'Construction cost by algebra dimension',26,700)
    label(26,74,'Presentation products per input, excluding shared setup')
    label(26,108,'1.2M',14)
    for j in range(5):
        y=104+j*76
        if j:label(20,y+5,['','900k','600k','300k','0'][j],13)
        print(f'<path stroke="#c6cfda" d="M65 {y}H770"/>',file=f)
    for i in [5,10,15,20,25,30,35,40,45,50,54]:
        label(53+(i-3)*13.7,430,i,13)
    for color,vals,x,title in [('#b74e29',[int(a['mul'])+int(b['mul']) for a,b in zip(base,prev)],26,'#2817 filtered generators'),('#137566',[int(a['mul']) for a in out[1::2]],373,'Nine auxiliaries, no cubics')]:
        print(f'<circle cx="{x+6}" cy="468" r="6" fill="{color}"/>',file=f)
        label(x+21,473,title,16,600)
        print(title,max(vals))
        points=''.join(f'M{65+(int(a["dim"])-3)*13.7:.1f} {408-v*304/1200000:.1f}h.1' for a,v in zip(base,vals))
        print(f'<path d="{points}" stroke="{color}" stroke-width="5" stroke-linecap="round" opacity=".8"/>',file=f)
    label(26,497,'#2818  ·  [pcc:unverified]',11)
    print('</g></svg>',file=f)
