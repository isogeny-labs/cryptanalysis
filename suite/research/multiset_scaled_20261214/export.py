"""Generate the scaled dictionary from a coloring and quotient incidence."""
import json
from fit import Model, incidence, bits, sys, Path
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


def main(dest,path):
    masks,sizes = incidence(dest)
    points = sorted(masks)
    rows = [list(map(int,line.split())) for line in path.read_text().splitlines()]
    assert len(rows)==58 and all(r[0]==0 for r in rows)
    assert sorted(i for r in rows for i in r[1:])==list(range(len(points)))
    colors = []
    for row in rows:
        color = {}
        for i in row[1:]:
            p = points[i]
            for t in range(13):
                if masks[p]>>t&1:
                    assert t not in color
                    color[t] = p
        colors.append(color)
    assert len(colors[0])==13
    model = Model(masks)
    targets = {}
    groups = defaultdict(list)
    for j,c in enumerate(colors[1:],1):
        heights = model.fit(c)
        assert heights and all(heights)
        targets[j] = dict(zip(sorted(set(c.values())),heights,strict=True))
        groups[bits(*c)].append(j)
    forms = {}
    for scope,keys in groups.items():
        domain = [p for p in points if masks[p]&scope]
        for j,v in zip(keys,interpolate(domain,[targets[j] for j in keys]),strict=True):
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
    main(Path(sys.argv[1]),Path(sys.argv[2]))
