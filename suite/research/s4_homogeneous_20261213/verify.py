"""External evaluation, graph and coefficient audit for both byte streams."""
import csv
from hashlib import sha256
from io import BytesIO
from pathlib import Path
import sys

import numpy as np

PARENT=Path(__file__).resolve().parent.parent/'s4_widepair_20261213'
sys.path.insert(0,str(PARENT))
from audit import rank, grid, resultant, mul
from lift import MON, PAIRS, read_rows
from math import comb


def expansion(path):
    slots=[]
    low=set()
    for line in path.read_text().splitlines():
        p={}
        for token in line.split():
            xyz,c=token.split(':')
            e=tuple(map(int,xyz))
            assert e not in p and len(e)==3 and sum(e)<=8 and 0<int(c)<13
            p[e]=int(c)
        if len(slots)>=4:
            assert set(p)<={tuple(x+y for x,y in zip(a,b)) for a in low for b in low}
        if len(slots)<23:
            assert len(p)==1 and list(p.values())==[1]
            low.update(p)
        slots.append(p)
    assert len(slots)==57 and slots[:4]==[{e:1} for e in MON[:4]]
    idx={e:i for i,e in enumerate(MON)}
    a=np.zeros((1653,969),dtype=np.int32)
    for k,(i,j) in enumerate(PAIRS):
        for e,x in slots[i].items():
            for f,y in slots[j].items():
                a[k,idx[tuple(b+c for b,c in zip(e,f))]]+=x*y
    return slots,a%13


def read(f,rows,cols):
    return np.frombuffer(f.read(rows*cols),dtype=np.uint8).reshape(rows,cols)


def load(tmp,name):
    slots,a=expansion(Path('block.txt') if name=='new' else PARENT/'block.txt')
    with (tmp/(name+'.template')).open('rb') as f:
        basis=np.frombuffer(f.read(1938),dtype='<u2')
        section=read(f,969,1653)
        kernel=read(f,684,1653)
        assert not f.read()
    assert np.array_equal(basis[:57],np.arange(57))
    rest=sorted(set(range(1653))-set(basis))
    assert len(rest)==684 and not section[:,rest].any()
    assert section.max()<13 and kernel.max()<13
    assert np.array_equal(kernel[:,rest],np.eye(684))
    assert np.array_equal(mul(section,a),np.eye(969))
    assert not mul(kernel,a).any()
    if name=='orig':
        pins={r.split()[1]:r.split()[0] for r in (PARENT/'outputs.sha256').read_text().splitlines()}
        for k,x in [('basis',basis),('section',section[:,basis]),('kernel',kernel.astype(np.int8))]:
            out=BytesIO()
            np.save(out,x)
            assert sha256(out.getvalue()).hexdigest()==pins[k+'.npy']
    else:
        assert all(len(set(map(sum,p)))==1 for p in slots)
        assert sum(map(len,slots))==96
        degrees=np.array([sum(next(iter(p))) for p in slots])
        assert list(np.bincount(degrees))==[1,3,6,4,9,4,5,8,17]
        sums=np.array([degrees[i]+degrees[j] for i,j in PAIRS])
        assert not section[sums[None,:]!=np.array(list(map(sum,MON)))[:,None]].any()
    with (tmp/(name+'.log')).open() as f:
        _,m,b,i,nz,kn,c=f.readline().split(',')
        assert list(map(int,[nz,kn,c]))==[np.count_nonzero(x) for x in (section,kernel,kernel[0])]
        stats=list(csv.DictReader(f))
    assert len(stats)==182
    return a,section,kernel,stats


def verify(tmp,name):
    a,section,kernel,stats=load(tmp,name)
    groups=read_rows(tmp/'rows')
    omit={v[0]:v[2:] for v in (list(map(int,r.split())) for r in (PARENT/'omit.txt').read_text().splitlines())}
    widths=np.count_nonzero(section,axis=1)
    with (tmp/'forms').open('rb') as f,(tmp/(name+'.bin')).open('rb') as eq, (tmp/(name+'.pairs')).open('xb') as dest:
        for mask in range(8192):
            w=mask.bit_count()
            if w<12:continue
            xyz,v=grid(mask)
            g=groups['G',mask]
            grid_rows=np.stack(list(g.values()))
            assert not mul(grid_rows,v.T).any()
            for d in range(w,17):
                layer=np.stack([r for (_,s),r in g.items() if sum(MON[s])==d-w])
                lo,hi=comb(d+2,3),comb(d+3,3)
                assert not layer[:,hi:].any() and rank(layer[:,lo:hi])==hi-lo==len(layer)
            for t in range(13):
                row={k:int(x) for k,x in stats.pop(0).items()}
                assert (row['mask'],row['t'])==(mask,t)
                zeros=v[[resultant(*p,t)==0 for p in xyz]]
                n=f.read(1)[0]
                assert len(zeros)==n
                free=np.frombuffer(f.read(2*n),dtype='<u2')
                nf=read(f,969,n)
                old=read(f,1653,n)
                assert rank(zeros[:,free])==n
                assert np.array_equal(nf[free],np.eye(n))
                assert np.array_equal(mul(zeros[:,free],nf.T),zeros)
                pairs=mul(a,nf)
                if name=='orig':assert np.array_equal(old,pairs)
                dest.write(pairs.astype(np.uint8).tobytes())
                assert rank(pairs[:57])==n
                evaluated=mul(zeros,a[:57].T)
                pair_eval=np.stack([evaluated[:,i]*evaluated[:,j]%13 for i,j in PAIRS],axis=1)
                assert np.array_equal(mul(zeros[:,free],pairs.T),pair_eval)
                retained=np.stack([groups['Q',t][0,i] for i in range(len(xyz)) if i not in omit[w]])
                plain=np.vstack((grid_rows,retained))
                assert rank(mul(retained,v.T))==len(xyz)-n
                matrix=read(eq,1643,1653)
                assert matrix.max()<13 and np.array_equal(matrix[:684],kernel)
                assert (matrix[:,57:]!=0).any(axis=1).all()
                assert np.array_equal(mul(matrix[684:],a),plain)
                assert np.array_equal(matrix[684:],(mul(plain,section)+kernel[0])%13)
                assert not mul(matrix,pairs).any()
                products=int(np.count_nonzero(plain,axis=0)@widths)
                assert row['mul']==products and row['inv']==0
                assert row['add']==products+959*np.count_nonzero(kernel[0])
                assert row['nnz']==np.count_nonzero(matrix)
                affine=684+len(grid_rows)+len(xyz)-n
                heads=affine-(57-n)
                assert affine==1653-n and heads==1596
                print(name,mask,t,n,affine,heads,products,row['add'],row['nnz'],sep=',')
        assert not stats and not eq.read() and not f.read()


if __name__=='__main__':
    print("name,mask,t,n,affine,heads,mul,add,nnz")
    for name in ('orig','new'):
        verify(Path(sys.argv[1]),name)
