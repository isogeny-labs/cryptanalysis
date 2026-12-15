"""Pack shared indicators using quotient incidence alone."""
from collections import defaultdict
import json
from pathlib import Path
import sys

from incidence import incidence
sys.path.insert(0,str(Path('../multiset_cubic_width_20261214').resolve()))
from construct import Space, upto


def columns(points):
    pool = {():bytes([1])*len(points)}
    cols = list(zip(*points))
    for u in upto(3,12):
        if u:
            pool[u] = bytes(x*y%13 for x,y in zip(pool[u[:-1]],cols[u[-1]]))
        yield pool[u]


def bits(*indices):
    return sum(1<<t for t in indices)


def pack(masks):
    pool = defaultdict(list)
    for p in sorted(masks,reverse=True):
        pool[masks[p]].append(p)

    def take(*groups):
        return {pool[bits(*g)].pop() for g in groups}

    # The four large fibers adjacent to 7. Put ten colors avoiding 7
    # first, then 31 meeting 7, then the rest.
    a = [take([0,1,5,12]) for _ in range(4)]
    for i in (0,1,5,12):
        triple = sorted({0,1,5,12}-{i})
        for j in range(9):
            if i and j<4:
                a.append(take([*triple,7],[i]))
            elif (i and j<6) or (not i and j<4):
                a.append(take(triple,[i,7]))
            else:
                a.append(take(triple,[i]))
        if i:
            for _ in range(3):
                a.append(take([0,i],sorted({1,5,12,7}-{i})))
    hit = [s for s in a if any(masks[p] & bits(7) for p in s)]
    miss = [s for s in a if s not in hit]
    assert len(hit)==31 and len(miss)==18
    shared = miss[:10]+hit+miss[10:]
    for i in range(26):
        if i<6:
            shared[i] |= take([3,6,7])
        elif i<8:
            shared[i] |= take([3,7],[6])
        elif i<10:
            shared[i] |= take([3],[6,7])
        elif i<16:
            shared[i] |= take([3,6])
        else:
            shared[i] |= take([3],[6])
        if i<25:
            shared[i] |= take([2,9]) if i<12 else take([2],[9])

    # Pack the other component by whole blocks, triples and matching pairs.
    group = {4,8,10,11}
    b = [take(group) for _ in range(4)]
    for i in sorted(group):
        b.extend(take(group-{i},[i]) for _ in range(9 if i==10 else 8))
    for i in (8,10,11):
        b.extend(take([4,i],group-{4,i}) for _ in range(4))
    covers = {(j,0):s|r for j,(s,r) in enumerate(zip(shared,b,strict=True),1)}
    covers[55,0] = take([0,1],[5,12],[10])

    # Two disjoint pairs per branch. Use shared points on both members
    # first, then zip the private points. Only these five slots branch.
    remaining = sorted(p for ps in pool.values() for p in ps)
    for branch,parts in enumerate([[(0,1),(4,8)],[(5,12),(10,11)]],1):
        for u,v in parts:
            select = lambda m:[p for p in remaining if masks[p]&bits(u,v)==m]
            both = [{p} for p in select(bits(u,v))]
            single = [{p,q} for p,q in zip(select(bits(u)),select(bits(v)))]
            assert len(both+single)>=5
            for j,s in enumerate((both+single)[:5],50):
                covers.setdefault((j,branch),set()).update(s)
    used = set().union(*(s for (j,k),s in covers.items() if k!=2))
    covers[56,0] = {next(p for p in remaining if masks[p]&1 and p not in used)}
    return covers


def interpolate(points,targets):
    # Keep polynomial coefficients in low lanes. At full rank each
    # characteristic function reduces uniquely on the graded pivot words.
    space = Space()
    for i,v in enumerate(columns(points)):
        space.insert(bytes(i)+b'\1'+bytes(454-i)+v,455)
        if len(space.p)==len(points):
            break
    assert len(space.p)==len(points)
    for target in targets:
        r = space.insert(bytes(455)+bytes(p in target for p in points),455)
        yield list(bytes(-x%13 for x in r).rstrip(b'\0'))


def main(dest):
    masks,sizes = incidence(dest/'parent')
    covers = pack(masks)
    active = defaultdict(list)
    decoding = [[] for _ in sizes]
    for (j,b),cover in sorted(covers.items()):
        fibers = [t for t,n in enumerate(sizes) if n>j and
                  (not b or b==(1 if t in (0,1,4,8) else 2))]
        active[bits(*fibers)].append((j,b))
        for t in fibers:
            p, = [x for x in cover if masks[x]>>t&1]
            decoding[t].append(p)
    for t,pts in enumerate(decoding):
        zero, = [p for p,m in masks.items() if m>>t&1 and p not in pts]
        assert len(set(pts))==len(pts)==sizes[t]-1
        pts.insert(0,zero)
    forms = {}
    for mask,keys in active.items():
        points = sorted(p for p,m in masks.items() if mask&m)
        for key,v in zip(keys,interpolate(points,[covers[k] for k in keys]),strict=True):
            forms[key] = v
        print(mask,len(points),keys[0],keys[-1],len(forms[key]),flush=True)
    out = dict(forms=[[j,b,v] for (j,b),v in sorted(forms.items())],decode=decoding)
    (dest/'flag_shared.json').write_text(json.dumps(out,separators=(',',':'))+'\n')


if __name__=='__main__':
    main(Path(sys.argv[1]))
