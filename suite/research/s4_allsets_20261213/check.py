"""Verify all subset ranks by restriction and check representative emitted matrices."""
import csv
from collections import defaultdict
from hashlib import sha256
from pathlib import Path
from math import comb
import sys
import numpy as np

H=Path('../s4_homogeneous_20261213')
sys.path.insert(0,str(H))
from verify import expansion, read, grid, mul, rank, resultant, MON
import lzma


def records(path):
    with path.open() as f:
        return [{k:int(v) for k,v in r.items()} for r in csv.DictReader(f)]


def template(path):
    pin=(H/'outputs.sha256').read_text().splitlines()
    assert sha256(path.read_bytes()).hexdigest()==next(r.split()[0] for r in pin if r.endswith('  new.template'))
    with path.open('rb') as f:
        basis=np.frombuffer(f.read(2*969),dtype='<u2')
        s=read(f,969,1653)
        kernel=read(f,684,1653)
        assert not f.read()
    _,a=expansion(H/'block.txt')
    other=sorted(set(range(1653))-set(basis))
    assert np.array_equal(kernel[:,other],np.eye(684))
    assert not s[:,other].any() and np.count_nonzero(kernel[0])==2
    assert np.array_equal(mul(s,a),np.eye(969))
    assert not mul(kernel,a).any()
    return a,s,kernel


def check(path):
    a,s,kernel=template(path/'template')
    support=np.count_nonzero(s,axis=1)
    g={r['mask']:r for r in records(path/'grid.csv')}
    q={(r['w'],r['t']):r for r in records(path/'quartic.csv')}
    dims={(r['mask'],r['t']):r['n'] for r in records(path/'dims.csv')}
    assert len(g)==8191 and len(q)==169 and len(dims)==106483
    full,v=grid(8191)
    slot_eval=mul(v,a[:57].T)
    masks=np.arange(1,8192,dtype=np.int64)
    # Independent direct support containment, no subset transform or quartic coefficients.
    roots={}
    for t in range(13):
        select=[i for i,p in enumerate(full) if resultant(*p,t)==0]
        roots[t]=select
        assert rank(slot_eval[select])==len(select)
        observed=np.zeros(8191,dtype=int)
        for i in select:
            x,y,z=full[i]
            need=(1<<x)|(1<<y)|(1<<z)
            observed+=((masks&need)==need)
        assert np.array_equal(observed,[dims[m,t] for m in range(1,8192)])
    data=lzma.decompress((H/'new.log.xz').read_bytes())
    assert sha256(data).hexdigest()==next(r.split()[0] for r in (H/'outputs.sha256').read_text().splitlines() if r.endswith('  new.log'))
    trimmed=[{k:int(v) for k,v in r.items()} for r in csv.DictReader(data.decode().splitlines()[1:])]
    old={(r['mask'],r['t']):r for r in trimmed}
    assert len(old)==182
    bins=defaultdict(list)
    with (path/'cases.csv').open('w') as f,(path/'wide.csv').open('w') as wide:
        print('mask,t,w,n,grid_rank,q_rank,affine,heads,terms,mul,add,inv',file=f)
        print('mask,t,n,mul,trim_mul,extra_mul,extra_add',file=wide)
        for m in range(1,8192):
            w=m.bit_count()
            size=comb(w+2,3)
            b=g[m]
            assert (b['w'],b['head'],b['rows'])==(w,comb(w+2,2),969-size)
            for t in range(13):
                qt=q[w,t]
                assert qt['rows']==size
                n=dims[m,t]
                assert 0<=n<=min(size,57)
                r_grid=969-size
                r_q=size-n
                affine=684+r_grid+r_q
                heads=affine-(57-n)
                assert affine==1653-n and heads==1596
                terms=b['terms']+qt['terms']
                products=b['mul']+qt['mul']
                adds=products+2*969
                print(m,t,w,n,r_grid,r_q,affine,heads,terms,products,adds,0,sep=',',file=f)
                bins[w].append((n,products,adds))
                if w>=12:
                    prev=old[m,t]
                    diff=products-prev['mul']
                    extra=adds-prev['add']
                    assert extra==diff+20 and diff>0
                    print(m,t,n,products,prev['mul'],diff,extra,sep=',',file=wide)
    with (path/'widths.csv').open('w') as f:
        print('w,cases,empty,single,min_n,max_n,min_mul,max_mul,mul,add',file=f)
        for w,lst in bins.items():
            n,p,c=map(list,zip(*lst))
            assert len(n)==13*comb(13,w)
            print(w,len(n),n.count(0),n.count(1),min(n),max(n),min(p),max(p),sum(p),sum(c),sep=',',file=f)
    # Cold witnesses at every width. Recover ordinary equations from the emitted pairs.
    checks=[]
    for w in range(1,14):
        m=(1<<w)-1
        pts,e=grid(m)
        for t in (0,1,7):
            matrix=np.fromfile(path/f'{m}-{t}.bin',dtype=np.uint8).reshape(1653,1653)
            assert matrix.max()<13 and np.array_equal(kernel,matrix[:684])
            assert (matrix[:,57:]!=0).any(axis=1).all()
            plain=mul(matrix[684:],a)
            assert np.array_equal((mul(plain,s)+kernel[0])%13,matrix[684:])
            h=969-len(pts)
            gr,qr=plain[:h],plain[h:]
            assert not mul(gr,e.T).any()
            degrees=np.max((gr!=0)*np.array([sum(x) for x in MON]),axis=1)
            for d in range(w,17):
                lo,hi=comb(d+2,3),comb(d+3,3)
                layer=gr[degrees==d,lo:hi]
                assert len(layer)==hi-lo and rank(layer)==hi-lo
            vals=np.array([resultant(*p,t) for p in pts])
            assert np.array_equal(mul(qr,e.T),e[:,:len(pts)].T*vals%13)
            assert rank(mul(qr,e.T))==len(pts)-dims[m,t]
            rows=e[vals==0]
            assert rank(mul(rows,a[:57].T))==dims[m,t]
            charges=(path/f'{m}-{t}.stats').read_text().splitlines()
            assert charges[0]=='setup,1038002,1017048,835'
            p=int(np.count_nonzero(plain,axis=0)@support)
            assert p==g[m]['mul']+q[w,t]['mul']
            nnz=np.count_nonzero(matrix)
            assert charges[1]==f'emission,{p},{p+1938},0,{nnz}'
            checks.append((m,t,dims[m,t],nnz,sha256(matrix.tobytes()).hexdigest()))
    assert {0,1}<=set(x[2] for x in checks)
    with (path/'examples.csv').open('w') as f:
        print('mask,t,n,nnz,sha256',file=f)
        for r in checks:print(*r,sep=',',file=f)


if __name__=='__main__':
    check(Path(sys.argv[1]))
