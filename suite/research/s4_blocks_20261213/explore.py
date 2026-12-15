"""Local exploratory SAT search. Verify positive witnesses independently."""
import itertools as it
import subprocess
import sys

def layer(n):
    return [(i,j,k,n-i-j-k) for i in range(n+1)
            for j in range(n-i+1) for k in range(n-i-j+1)]

def plus(x,y):
    return tuple(a+b for a,b in zip(x,y))

def minus(x,y):
    return tuple(a-b for a,b in zip(x,y))

B=layer(6)
ids={x:i+1 for i,x in enumerate(B)}
forced=[x for x in B if max(x)>=5 or sorted(x)==[0,0,2,4]]
choices=[ids[x] for x in B if x not in forced]
pairs={p:[] for p in layer(12)}
clauses=[[ids[x]] for x in forced]
last=len(B)

def variable():
    global last
    last+=1
    return last

for x,y in it.combinations_with_replacement(B,2):
    h=variable()
    pairs[plus(x,y)].append((x,y,h))
    clauses.extend([[-h,ids[x]],[-h,ids[y]],[h,-ids[x],-ids[y]]])
for group in pairs.values():
    clauses.append([h for x,y,h in group])

# Valid consequences of the face enumeration for each face.
for j in range(4):
    xs=[x for x in B if x[j]==0]
    mids=[ids[x] for x in xs if max(x)==3 and x.count(3)==2]
    inner=[ids[x] for x in xs if x.count(0)==1]
    for bits in it.product((0,1),repeat=3):
        forbid=[v if not b else -v for v,b in zip(mids,bits)]
        need=[4,4,2,0][sum(bits)]
        if need:
            for group in it.combinations(inner,len(inner)-need+1):
                clauses.append(forbid+list(group))
# Break coordinate symmetry by sorting midpoint patterns.
edges=[x for x in B if x.count(3)==2]
for pattern in it.product((0,1),repeat=6):
    chosen=dict(zip(edges,pattern))
    if any(tuple(chosen[tuple(x[i] for i in perm)] for x in edges)<pattern
           for perm in it.permutations(range(4))):
        clauses.append([ids[x] if not b else -ids[x] for x,b in chosen.items()])

def cuts(S):
    for p in layer(18):
        active={x for x in S if minus(p,x) in pairs}
        first=min(active)
        reached={first}
        todo=[first]
        while todo:
            x=todo.pop()
            for y,z,_ in pairs[minus(p,x)]:
                if y in S and z in S:
                    for w in (y,z):
                        if w not in reached:
                            reached.add(w)
                            todo.append(w)
        if active==reached:
            continue
        # A selected vertex in the component needs a crossing triple.
        crossing={h for x in reached for y,z,h in pairs[minus(p,x)]
                  if y not in reached or z not in reached}
        yield [-ids[first],-ids[min(active-reached)]]+sorted(crossing)

def counter(k):
    old=[]
    for v in choices:
        now=[variable() for _ in range(k)]
        clauses.append([-v,now[0]])
        for i,w in enumerate(old):
            clauses.append([-w,now[i]])
            clauses.append([-w,-v]+(now[i+1:i+2]))
        old=now

def solve(n):
    base=len(clauses)
    counter(n-len(forced))
    for trial in range(40):
        with open(sys.argv[1],'w') as f:
            print('p cnf',last,len(clauses),file=f)
            for row in clauses:
                print(*row,0,file=f)
        proc=subprocess.run(['cadical','-q','-t','25',sys.argv[1]],capture_output=True,text=True)
        if proc.returncode!=10:
            print(n,trial,'exit',proc.returncode,flush=True)
            del clauses[base:]
            return proc.returncode
        pos={int(v) for l in proc.stdout.splitlines() if l.startswith('v ') for v in l.split()[1:]}
        S={x for x in B if ids[x] in pos}
        assert len(S)<=n
        bad=list(cuts(S))
        print(n,trial,len(bad),':'.join(''.join(map(str,x[:3])) for x in sorted(S)),flush=True)
        if not bad:
            del clauses[base:]
            return 10
        clauses.extend(bad)
    del clauses[base:]
    return 0

if __name__=='__main__':
    n=42
    seen=set()
    while n not in seen and n<47:
        seen.add(n)
        status=solve(n)
        n+=-1 if status==10 else 1
