"""Deterministic candidate generation and interpolation separation."""
import csv
from functools import lru_cache
from itertools import combinations_with_replacement as multisets
import lzma
from pathlib import Path
import subprocess
import sys

ROOT=Path(__file__).resolve().parent

def layer(d):
    return [(a,b,d-a-b) for a in range(d+1) for b in range(d-a+1)]

B=[x for d in range(8) for x in layer(d)]
ID={x:i for i,x in enumerate(B,1)}

def add(x,y):
    return tuple(a+b for a,b in zip(x,y))

def write(path,k,cuts):
    clauses=[]
    count=len(B)
    def fresh():
        nonlocal count
        count+=1
        return count
    pairs={x:[] for d in range(15) for x in layer(d)}
    for x,y in multisets(B,2):
        if x==B[0]:
            continue
        h=fresh()
        pairs[add(x,y)].append(h)
        clauses.extend([[-h,ID[x]],[-h,ID[y]],[h,-ID[x],-ID[y]]])
    for x,opts in pairs.items():
        if sum(x)<=1:
            clauses.append([ID[x]])
        elif sum(x)<=7:
            # A chosen monomial must also split, so this is unconditional.
            clauses.append(opts)
        else:
            clauses.append(opts)
    forced=[ID[x] for x in B if max(*x,7-sum(x))>=6]
    clauses.extend([[v] for v in forced])
    old=[]
    for v in ID.values():
        if v in forced:
            continue
        new=[fresh() for _ in range(k-len(forced))]
        clauses.append([-v,new[0]])
        for j,h in enumerate(old):
            clauses.extend([[-h,new[j]],[-h,-v]+new[j+1:j+2]])
        old=new
    clauses.extend(cuts)
    with open(path,'w') as f:
        print('p cnf',count,len(clauses),file=f)
        for row in clauses:
            print(*row,0,file=f)

def quad(x,y):
    return (x-y)**2,-2*(x+y)*(x*y+1)-4,(x*y-1)**2-4*(x+y)

@lru_cache(None)
def values(mask,t):
    p=[]
    for x,y,z in multisets([i for i in range(13) if mask>>i&1],3):
        a,b,c=quad(x,y)
        d,e,f=quad(z,t)
        if ((a*f-c*d)**2-(b*d-a*e)*(c*e-b*f))%13==0:
            p.append((x+y+z,x*y+y*z+z*x,x*y*z))
    return [[x**a*y**b*z**c%13 for x,y,z in p] for a,b,c in B]

def cut(mask,t,n,chosen):
    cols=values(mask,t)
    assert len(cols[0])==n
    piv={}
    def reduce(v):
        for j,w in piv.items():
            if v[j]:
                v=[(a-v[j]*b)%13 for a,b in zip(v,w)]
        return v
    for i in chosen:
        v=reduce(cols[i-1])
        if any(v):
            j=next(j for j,a in enumerate(v) if a)
            inv=pow(v[j],-1,13)
            piv[j]=[a*inv%13 for a in v]
            if len(piv)==n:
                return []
    outside=[i for i in range(1,len(B)+1) if any(reduce(cols[i-1]))]
    assert outside, "even the full block fails"
    return outside

def cases():
    with lzma.open(ROOT.parent/'s4_blocks_20261213/results.csv.xz','rt') as f:
        return sorted([(int(r['mask']),int(r['t']),int(r['dim'])) for r in csv.DictReader(f)],key=lambda r:-r[2])

def run(path):
    panel=cases()
    cuts=[]
    for k in range(54,61):
        for trial in range(24):
            write(path,k,cuts)
            p=subprocess.run(['cadical','-q','-t','30',path],capture_output=True,text=True)
            if p.returncode!=10:
                print(k,trial,'exit',p.returncode,flush=True)
                break
            pos={int(v) for l in p.stdout.splitlines() if l.startswith('v ') for v in l.split()[1:]}
            chosen=[i for i in ID.values() if i in pos]
            assert len(chosen)<=k
            encoded=':'.join(''.join(map(str,B[i-1])) for i in chosen)
            for mask,t,n in panel:
                clause=cut(mask,t,n,chosen)
                if clause:
                    cuts.append(clause)
                    print(k,trial,mask,t,n,len(clause),encoded,flush=True)
                    break
            else:
                print(k,trial,'success',encoded,flush=True)
                return
if __name__=='__main__':
    run(sys.argv[1])
