"""Check all rank classes, plus actual quotient functions on matched inputs."""
import csv
from hashlib import sha256
from itertools import combinations_with_replacement
import lzma
from pathlib import Path
import subprocess
import sys
import numpy as np
from charges import charges

H=Path('../s4_homogeneous_20261213')
P=Path('../s4_allsets_20261213')
sys.path.insert(0,str(H))
from verify import expansion, grid, rank, resultant, mul

I=np.eye(57,dtype=np.int64)
pairs=list(combinations_with_replacement(range(1,57),2))
i,j=map(np.array,zip(*pairs))


def table(path,n):
    a=np.fromfile(path,dtype=np.uint8).reshape(1653,57).astype(np.int64)
    assert a.max()<13
    change=a[:57]
    assert rank(change)==57 and np.array_equal(change[0],I[0])
    b=np.zeros((57,57,57),dtype=np.int64)
    b[0]=b[:,0]=I
    b[i,j]=b[j,i]=a[57:]
    # Direct cubic diamonds. Each row uses two reductions of the same cubic.
    def cubic(x,y):
        return (b[x,x]@b[:,y]-b[x,y]@b[x])%13
    if n==0:
        witnesses=[cubic(1,2)]+[cubic(2 if k!=2 else 3,k) for k in range(1,57)]
    elif n==56:
        witnesses=[cubic(1,56)]
    elif n==57:
        witnesses=[]
    else:
        witnesses=[cubic(k,k+1 if k<56 else n) for k in range(n,57)]
    assert sorted(map(tuple,witnesses))==sorted(map(tuple,I[n:]))
    return change,b


def synthetic(root):
    # Square-zero algebra on the free variables. Supply the complete relation slice.
    a=np.zeros((1653,1653),dtype=np.uint8)
    np.fill_diagonal(a[:,57:],1)
    for n in range(58):
        a[1596:,:57]=np.diag(np.arange(57)>=n)
        a.tofile(root/'sample')
        output=subprocess.check_output([root/'compress',root/'sample',root/'out'],text=True)
        assert int(output.split(',')[0])==n
        change,b=table(root/'out',n)
        assert np.array_equal(change,I)
        assert not b[1:,1:,:n].any()


def audit(root):
    synthetic(root)
    dim=root/'data/dims.csv'
    assert sha256(dim.read_bytes()).hexdigest()=='c1f6bbc45ddcee70ba272c5497a39a691df5e3b292dc864c3261d08a729c646f'
    with dim.open() as f:
        dims={(int(m),int(t)):int(n) for m,t,n in list(csv.reader(f))[1:]}
    assert len(dims)==106483
    assert {p for p,n in dims.items() if n==57}=={(8191,0)}
    assert {p for p,n in dims.items() if n==56}=={(8191,t) for t in (1,5,10,12)}
    with (root/'ranks.csv').open('w') as f:
        print('mask,t,n,rows,rank2,rank3_slice,closure',file=f)
        for m in range(1,8192):
            for t in range(13):
                n=dims[m,t]
                assert 0<=n<=57
                print(m,t,n,1596,1596,1653-n,2 if n==57 else 3,sep=',',file=f)
    _,a=expansion(H/'block.txt')
    data=lzma.decompress((P/'examples.csv.xz').read_bytes())
    assert sha256(data).hexdigest()=='d32c81d8079a6c3a831260df7289bad2f8b2053336bf16aea3f2bddfaeaba1a7'
    cases=csv.DictReader(data.decode().splitlines())
    with (root/'costs.csv').open('w') as f:
        print('mask,t,n,base_mul,base_add,scale,forward,back,inv,adjust,table_sha256',file=f)
        for row in cases:
            m,t,n=(int(row[k]) for k in ('mask','t','n'))
            assert n==dims[m,t]
            def path(ext):return root/f'{m}-{t}.{ext}'
            assert sha256(path('bin').read_bytes()).hexdigest()==row['sha256']
            change,b=table(path('table'),n)
            pts,e=grid(m)
            old=mul(e[[resultant(*p,t)==0 for p in pts]],a[:57].T)
            # Read off the inverse by finding the unchanged free variables.
            free=[next(k for k,v in enumerate(change) if np.array_equal(v,I[h])) for h in range(n)]
            new=np.zeros((n,57),dtype=np.int64)
            new[:,:n]=old[:,free]
            assert np.array_equal(mul(new,change.T),old)
            assert rank(new)==n
            assert np.array_equal(mul(new,b[i,j].T),new[:,i]*new[:,j]%13)
            _,x,y,_,_=path('stats').read_text().splitlines()[1].split(',')
            k,s,u,v,r,c=map(int,path('cost').read_text().split(','))
            assert k==n and r==1653-n and c==int(n==56)
            assert charges(path("bin"))==(k,s,u,v,r,c)
            print(m,t,n,x,y,s,u,v,r,c,sha256(path('table').read_bytes()).hexdigest(),sep=',',file=f)


if __name__=='__main__':
    audit(Path(sys.argv[1]))
