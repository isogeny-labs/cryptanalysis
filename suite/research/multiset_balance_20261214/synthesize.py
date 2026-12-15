"""Generate the scaled dictionary from a coloring and quotient incidence."""
import json
import sys
from pathlib import Path
sys.path.insert(0,str(Path('../multiset_scaled_20261214').resolve()))
from fit import Model, incidence, bits, dual, height
from functools import lru_cache
from color import Space, columns, upto
from collections import defaultdict, Counter


def interpolate(points,targets):
    space = Space()
    for i,v in enumerate(columns(points)):
        if i==286:
            break
        space.insert(bytes(i)+b'\1'+bytes(285-i)+v,286)
    for target in targets:
        v = bytes(target.get(p,0) for p in points)
        neg = space.insert(bytes(286)+v,286)
        assert neg is not None
        yield list(bytes(-x%13 for x in neg).rstrip(b'\0'))


def main(dest,path,k):
    masks,sizes = incidence(dest)
    points = sorted(masks)
    rows = [list(map(int,line.split())) for line in path.read_text().splitlines()]
    assert len(rows)==58 and all(len(r)==13 for r in rows)
    colors=[]
    for row in rows:
        assert all(-1<=i<len(points) for i in row)
        colors.append({t:points[i] for t,i in enumerate(row) if i>=0})
    assert len(colors[0])==13
    for t in range(13):
        assert sorted(c[t] for c in colors if t in c)==[p for p in points if masks[p]>>t&1]
    for c in colors[1:]:
        assert all(c[t]==p for p in c.values() for t in c if masks[p]>>t&1)
    model = Model(masks)
    @lru_cache(None)
    def nine(scope):
        return dual([p for p in points if masks[p]&scope],9)
    targets = {}
    groups = defaultdict(list)
    for j,c in enumerate(colors[1:],1):
        heights = (model.fit(c) if (j>k) else
                   height(nine(bits(*c)),sorted(set(c.values()))))
        assert heights and all(heights)
        targets[j] = dict(zip(sorted(set(c.values())),heights,strict=True))
        groups[bits(*c)].append(j)
    forms = {}
    for scope,keys in groups.items():
        domain = [p for p in points if masks[p]&scope]
        for j,v in zip(keys,interpolate(domain,[targets[j] for j in keys]),strict=True):
            assert len(v)<=220 if not (j>k) else len(v)<=286
            forms[j] = v
    out = dict(forms=[forms[j] for j in range(1,58)],fibers=[])
    for t,n in enumerate(sizes):
        picks = [j for j in range(1,58) if t in colors[j]]
        assert len(picks)==n-1
        decode = [colors[j][t] for j in [0]+picks]
        heights = [targets[j][colors[j][t]] for j in picks]
        out['fibers'].append(dict(picks=picks,decode=decode,heights=heights))
    (dest/'scaled.json').write_text(json.dumps(out,separators=(',',':'))+'\n')
    print(len(groups),'domains',Counter(len(upto(3,10)[len(v)-1]) for v in forms.values()))


if __name__=='__main__':
    main(Path(sys.argv[1]),Path(sys.argv[2]),int(sys.argv[3]))
