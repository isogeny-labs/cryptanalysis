"""Check the schedule and report actual sizes by field and affine rank."""
import csv
from collections import defaultdict, Counter
from pathlib import Path
import sys

fields=(2,3,4,8,9,13)
controls=('zero','unit','slice','second','product','mixed')


def report(root):
    sizes=defaultdict(Counter)
    ranks=defaultdict(Counter)
    with (root/'cases.csv').open() as f:
        rows=csv.DictReader(f)
        for q in fields:
            for name in (map(str,range(q)) if q==13 else controls):
                for mask in range(1,2**q):
                    r=next(rows)
                    assert (int(r['q']),r['input'],int(r['mask']))==(q,name,mask)
                    n,k,s,h,d,b=(int(r[x]) for x in ('n','k','slots','rows','closure','bytes'))
                    w=mask.bit_count()
                    size=w*(w+1)*(w+2)//6
                    assert 0<=k<=min(n,4) and n<=size and (k==0)==(n==0)
                    assert s==4+n-k and h==s*(s-1)//2 and b==s*(s+h)
                    assert d==(2 if k==4 else 3)
                    if name=='zero':assert n==size and k==(1 if w==1 else 4)
                    if name=='unit':assert n==k==0
                    if name=='slice':assert k<=3
                    v=sizes[q]
                    v['cases']+=1
                    v['empty']+=n==0
                    v['singleton']+=n==1
                    v['defect']+=s>max(n,4)
                    v['closure2']+=d==2
                    v['max_slots']=max(v['max_slots'],s)
                    v['max_rows']=max(v['max_rows'],h)
                    v['max_bytes']=max(v['max_bytes'],b)
                    v['bytes']+=b
                    ranks[q][k]+=1
        assert next(rows,None) is None
    with (root/'sizes.csv').open('w') as f:
        cols='cases empty singleton defect closure2 max_slots max_rows max_bytes bytes'.split()
        print('q',*cols,'k0','k1','k2','k3','k4',sep=',',file=f)
        for q in fields:
            print(q,*(sizes[q][c] for c in cols),*(ranks[q][k] for k in range(5)),sep=',',file=f)


if __name__=='__main__':report(Path(sys.argv[1]))
