"""Independent orbit and action checks on all matched coefficient streams."""
import csv
from hashlib import sha256
from itertools import combinations_with_replacement, permutations
from pathlib import Path
import sys
import numpy as np
from recount import recount

P=Path('../s4_associators_20261213')
sys.path.insert(0,str(P))
import runpy
parent=runpy.run_path(str(P/"audit.py"))
table,rank,resultant,mul,expansion,grid,H,i,j=(parent[k] for k in "table rank resultant mul expansion grid H i j".split())

stages=['node','quartic','image','reduce','actions','powers','basis','emit']


def verify(prefix,w,t,n):
    data=np.fromfile(prefix.with_suffix('.cert'),dtype=np.uint8).astype(np.int64)
    assert data.max()<13
    terms=list(combinations_with_replacement(range(w),3))
    d=len(terms)
    h=data[:w]
    a=data[w:w+d*d].reshape(d,d)
    nf=data[w+d*d:w+d*d+d*n].reshape(d,n)
    actions=data[w+d*d+d*n:].reshape(3,n,n)
    assert all((pow(x,w,13)+sum(int(v)*pow(x,k,13) for k,v in enumerate(h)))%13==0 for x in range(w))
    triples=np.array(terms)
    vals=np.array([resultant(*p,t) for p in terms])
    zero=vals==0
    assert sum(zero)==n
    # Average all six permutations explicitly. Products fit signed int64.
    exps=np.array(terms[::-1])
    powers=np.arange(w,dtype=np.int64)[:,None]**np.arange(w)%13
    ev=sum(np.prod([powers[triples[:,s,None],exps[None,:,k]] for k,s in enumerate(p)],axis=0)
           for p in permutations(range(3)))*11%13
    assert rank(ev)==d
    assert np.array_equal(mul(ev,a.T),vals[:,None]*ev%13)
    assert not mul(a,nf).any()
    if n:
        assert rank(nf)==n
        cols=[next(k for k,v in enumerate(nf) if np.array_equal(v,row)) for row in np.eye(n)]
        basis=ev[zero][:,cols]
        assert rank(basis)==n and np.array_equal(mul(basis,nf.T),ev[zero])
        x,y,z=triples[zero].T
        for b,v in zip(actions,(x+y+z,x*y+x*z+y*z,x*y*z)):
            assert np.array_equal(mul(basis,b.T),v[:,None]*basis%13)
    return zero,a,nf,actions


def check(root):
    data=(P/'costs.csv').read_bytes()
    assert sha256(data).hexdigest()=='03ac5d9efbfb7840ae3ae3f137702c9d3ec070e5e002cdabee6451e2969cb510'
    block,a=expansion(H/'block.txt')
    with (root/'costs.csv').open('w') as f:
        print('mask,t,n,'+','.join(s+'_'+v for s in stages for v in ('mul','add','inv'))+',cert_sha256',file=f)
        for r in csv.DictReader(data.decode().splitlines()):
            m,t,n=(int(r[k]) for k in ('mask','t','n'))
            w=m.bit_count()
            assert m==(1<<w)-1
            p=root/f'{m}-{t}'
            out=p.with_suffix('.table')
            assert sha256(out.read_bytes()).hexdigest()==r['table_sha256'],(m,t,n)
            change,b=table(out,n)
            zero,image,nf,actions=verify(p,w,t,n)
            _,e=grid(m)
            old=mul(e[zero],a[:57].T)
            free=[next(k for k,v in enumerate(change) if np.array_equal(v,row)) for row in np.eye(57)[:n]]
            new=np.zeros((n,57),dtype=np.int64)
            new[:,:n]=old[:,free]
            assert rank(new)==n and np.array_equal(mul(new,change.T),old)
            assert np.array_equal(mul(new,b[i,j].T),new[:,i]*new[:,j]%13)
            costs=list(csv.reader(p.with_suffix('.stats').read_text().splitlines()))
            assert costs.pop()==['dimension',str(n)]
            assert [x[0] for x in costs]==stages
            assert sum(int(x[3]) for x in costs)==len(e)
            expected=recount(w,t,n,image,nf,actions,block)
            for s,cost in zip(costs,expected,strict=True):
                assert tuple(map(int,s[1:]))==cost,(m,t,s,cost)
            print(m,t,n,*(v for x in costs for v in x[1:]),sha256(p.with_suffix('.cert').read_bytes()).hexdigest(),sep=',',file=f)


if __name__=='__main__':
    check(Path(sys.argv[1]))
