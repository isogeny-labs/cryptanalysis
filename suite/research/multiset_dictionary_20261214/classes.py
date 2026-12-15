from dual import *

def relevant(path,group):
    return any((masks[p]&group).bit_count()>=2 for p in path)


def stats(scope):
    z = dual(sorted(p for p,m in masks.items() if m&scope),10)
    left = scope&(A|D|E)
    right = scope^left
    L = defaultdict(list)
    R = defaultdict(list)
    for group,part,out,sign in [(B-1024,right,R,-1),(A-1,left,L,1)]:
        for path in cover(masks,scope,part):
            if relevant(path,group):
                syndrome = sig(path,z,sign)
                if out is R or syndrome in R:
                    out[syndrome].append(path)
    matches = L.keys()&R.keys()
    print(scope,len(next(iter(z.values()))),sum(len(L[s])*len(R[s]) for s in matches),len(matches),flush=True)
    for m in [L,R]:
        points = {p for s in matches for path in m[s] for p in path}
        print(Counter(masks[p] for p in points),flush=True)


masks,sizes = incidence(Path(sys.argv[1]))
for e in [C|E,D|E,D,C]:
    stats(A|B|e)
for i in (0,1,4,10):
    stats((A|B|C|E)^bits(i))
