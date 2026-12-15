"""Audit the dictionary and certify an upper bound on the number of low entries."""
from collections import Counter
import csv
from functools import lru_cache
from itertools import combinations_with_replacement as words
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

sys.path.insert(0,str(Path('../multiset_scaled_20261214').resolve()))
from test_scaled import audit, sylvester, evaluate

L=7475
S=8191^L
BIN=None


def bits(s):
    return [1<<i for i in range(13) if s>>i&1]


def checks(points,d):
    """Back-solve the evaluation matrix and verify every dependency."""
    n=len(points)
    coords=list(zip(*points))
    rows=[evaluate(w,coords) for k in range(d+1) for w in words(range(3),k)]
    piv={}
    for row in rows:
        v=list(row)
        for i in range(n):
            a=v[i]%13
            if not a:
                continue
            if i not in piv:
                inv=pow(a,-1,13)
                piv[i]=[x*inv%13 for x in v]
                break
            for j in range(i+1,n):
                v[j]-=a*piv[i][j]
    result=[]
    for free in sorted(set(range(n))-piv.keys()):
        v=[int(j==free) for j in range(n)]
        for i in sorted(piv,reverse=True):
            v[i]=-sum(x*y for x,y in zip(v,piv[i]))%13
        assert all(sum(x*y for x,y in zip(v,r))%13==0 for r in rows)
        result.append(v)
    return dict(zip(points,zip(*result),strict=True))


def domains():
    sites={}
    for a,b,c in words(range(13),3):
        p=((a+b+c)%13,(a*b+a*c+b*c)%13,a*b*c%13)
        mask=sum(1<<t for t in range(13) if not sylvester((a,b,c),t))
        if mask:
            assert p not in sites
            sites[p]=mask
    assert len(sites)==295
    return sorted(sites),[sites[p] for p in sorted(sites)]


def tables(tmp,points,m):
    for omit in [0]+bits(L):
        scope=L^omit
        z=checks([p for p,r in zip(points,m) if r&scope],9)
        d=len(next(iter(z.values())))
        data=[295,d,scope]
        for p,r in zip(points,m):
            data.extend([r,*z.get(p,bytes(d))])
        text=subprocess.check_output([BIN/'enumerate'],input=' '.join(map(str,data)),text=True)
        a,b,indep,forced,passed=map(int,text.splitlines()[-1].split())
        assert a*b==indep+forced+passed and len(text.splitlines())==passed+1
        (tmp/str(scope)).write_text(text)
    for degree in (9,10):
        z=checks(points,degree)
        d=len(z[points[0]])
        if degree==9:
            assert d<=100
            commands=[('low.txt',[BIN/'extensions',tmp])]
            rows=[[r,*z[p],*bytes(100-d)] for p,r in zip(points,m)]
        else:
            assert d==45
            commands=[(f'high{i}-128',[BIN/'cross',str(i),'128']) for i in (4,512)]
            rows=[[r,0,*z[p]] for p,r in zip(points,m)]
        raw='\n'.join(' '.join(map(str,row)) for row in rows)
        for name,cmd in commands:
            with (tmp/name).open('w') as f:
                subprocess.run(cmd,input=raw,text=True,stdout=f,check=True)


def certify(tmp,m):
    prices={}
    missed={}
    for line in Path('prices.txt').read_text().splitlines():
        i,b,w=line.split()
        if i=='fee':
            fee=int(w)
        elif i=='miss':
            missed[int(b)]=int(w)
        else:
            assert m[int(i)]&int(b) and int(w)>0
            prices[int(i),int(b)]=int(w)
    assert set(missed)==set(bits(8191))
    counts={b:sum(bool(r&b) for r in m) for b in missed}
    total=57*fee+sum(prices.values())+sum((58-counts[b])*v for b,v in missed.items())
    assert total==22434813<23000000

    @lru_cache(None)
    def cost(p,scope):
        return sum(prices.get((p,b),0) for b in bits(scope&m[p]))

    @lru_cache(None)
    def base(scope):
        return fee+sum(missed[b] for b in bits(8191^scope))

    @lru_cache(None)
    def cheapest(scope,left):
        if not left:
            return 0
        return min(cost(p,scope)+cheapest(scope,left^(r&scope))
                   for p,r in enumerate(m) if r&(left&-left) and not r&scope&~left)

    for scope in range(8192):
        large=scope&L
        h=8-large.bit_count()
        if h==0 and scope&128 and (scope&S).bit_count()>=4:
            continue
        # Ignore nonnegative costs on smaller memberships.
        assert base(scope)+cheapest(large,large)>=1000000*int(h>=2)
    with (tmp/'coverage.csv').open('w') as f:
        out=csv.writer(f,lineterminator='\n')
        out.writerow(['source','scope','covers','minimum'])
        for name,n in [('low.txt',113891),('high4-128',37356),('high512-128',37551)]:
            counts=Counter()
            least={}
            for line in (tmp/name).read_text().splitlines():
                scope,*row=map(int,line.split())
                assert sum(m[p]&scope for p in row)==scope
                assert all(r&scope for r in (m[p] for p in row))
                assert all(sum(bool(m[p]&b) for p in row)==1 for b in bits(scope))
                score=base(scope)+sum(cost(p,scope) for p in row)
                assert score>=1000000*int(name=='low.txt')
                counts[scope]+=1
                least[scope]=min(score,least.get(scope,score))
            assert sum(counts.values())==n
            for scope in sorted(counts):
                out.writerow([name,scope,counts[scope],least[scope]])
    print('Total price',total)


class PackingTests(unittest.TestCase):
    def test_packing(self):
        if BIN is None:
            self.skipTest('compile the enumeration helpers using ./replay.sh')
        with tempfile.TemporaryDirectory() as tmp:
            path=Path(tmp)
            (path/'scaled.json').write_bytes(Path('scaled.json').read_bytes())
            audit(path,BIN/'degree9')
            with (path/'degrees.csv').open() as f:
                rows=list(csv.DictReader(f))
            assert Counter(int(r['degree']) for r in rows)=={10:42,9:15}
            assert sum(int(r['terms']) for r in rows)==12011
            points,m=domains()
            tables(path,points,m)
            certify(path,m)
            for name in ['audit.csv','degrees.csv','coverage.csv']:
                self.assertEqual((path/name).read_bytes(),Path(name).read_bytes())


if __name__=='__main__':
    if len(sys.argv)==2 and Path(sys.argv[1]).is_dir():
        BIN=Path(sys.argv.pop(1))
    unittest.main()
