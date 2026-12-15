"""Strict matched joins and all ten budget classifications."""
import sys
import csv
import lzma
from collections import Counter
from pathlib import Path

def read(name, parent=None):
    root=Path('.') if not parent else Path(f'../s4_{parent}_20261213')
    with lzma.open(root/(name+'.csv.xz'),'rt') as f:
        return list(csv.DictReader(f))

nine=read('results','nine')[1::2]
nine_r=read('ranks','nine')[1::2]
qmin=read('results','qmin')
qmin_r=read('ranks','qmin')
full=read('results')
rank=read('ranks')
out=read('compact')
cr=read('compact-ranks')
cert=iter(read('certificates'))
assert len(out)==len({(r['mask'],r['t']) for r in out})==891
counts=[Counter() for _ in range(10)]
changes=Counter()
extra=[]
transitions=[]
with lzma.open(sys.argv[1] if len(sys.argv)>1 else 'budgets.csv.xz','wt',newline='') as f:
    w=csv.writer(f,lineterminator='\n')
    w.writerow(['mask','t','budget','category','least_aux','witness'])
    for x,y,p,q,a,b,r,c in zip(nine,nine_r,qmin,qmin_r,full,rank,out,cr,strict=True):
        def same(z):
            assert all(r[k]==z[k] for k in ['mask','t'])
        for z in (x,y,p,q,a,b,c):same(z)
        for z in (x,p,a):
            assert all(r[k]==z[k] for k in ['dim','setup_mul','setup_add','setup_inv'])
        for k in a.keys()-{'rows','mul','add'}:assert a[k]==r[k]
        assert int(a['rows'])>=int(r['rows'])==int(c['lower'])==int(c['linear'])+int(c['quadratic'])
        for k in ('mul','add'):assert int(r[k])==int(a[k])+int(r['mix'])
        assert x['graph']==y['graph']=='simple'
        assert p['aux']==r['minimum'] and p['h1']==r['h1']
        assert all(q[k]==c[k] for k in ('flat_dim','indices','loss','forced'))
        assert all(c[k]==b[k] for k in ('dreg','free','linear','rank3'))
        lo=int(r['minimum'])
        hi=int(r['dim'])-int(r['h1'])
        assert lo<=hi and int(q['dreg'])==(2 if hi==lo else 3)
        for budget in range(10):
            if budget>=hi:cat,aux,ref='2',hi,'compact'
            elif budget>=lo:cat,aux,ref='3',lo,'qmin' if hi<=9 else 'compact'
            else:cat,aux,ref='neither','',''
            counts[budget][cat]+=1
            w.writerow([r['mask'],r['t'],budget,cat,aux,ref])
        assert cat==c['dreg'] and aux==int(r['aux'])
        if cat=='3':
            item=next(cert)
            same(item)
            assert item['missing']==item['excess']=='0'
        if cat=='2' and y['dreg']=='3':extra.append((r['mask'],r['t'],hi))
        changes[q['dreg'],y['dreg'],cat]+=1
        if lo==8:transitions.append(tuple(int(z['mul']) for z in (x,p,a,r)))
assert next(cert,None) is None
print('qmin/nine/new',changes,extra)
for i,h in enumerate(counts):print(i,h['2'],h['3'],h['neither'])
for series in (nine,qmin,full,out):
    print('rows, mul, add, inv, with setup',*(sum(int(z[k]) for z in series) for k in ('rows','mul','add','inv')),*(sum(int(z[k])+int(z['setup_'+k]) for z in series) for k in ('mul','add','inv')))
for ref in (nine,qmin):
    print('individuals',Counter((int(r['mul'])>int(p['mul']))-(int(r['mul'])<int(p['mul'])) for r,p in zip(out,ref)))
print('eight',len(transitions),[sum(t) for t in zip(*transitions)],sum(t[3]<t[1] for t in transitions),sum(t[3]<t[0] for t in transitions))
print('flags,commutators,projection',sum(int(r['flags']) for r in out),sum(int(r['commutators']) for r in read('certificates')),Counter(r['projection'] for r in out))
