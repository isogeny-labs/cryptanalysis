"""Emit direct rules before any site enumeration or comparison."""
import json
from itertools import combinations_with_replacement
from pathlib import Path
import sys


def project(matrix, frame, y):
    rows = [matrix[i]+[y[i]] for i in frame]
    for i in range(4):
        p = next(k for k in range(i,4) if rows[k][i])
        rows[i],rows[p] = rows[p],rows[i]
        inv = pow(rows[i][i],-1,13)
        rows[i] = [inv*x%13 for x in rows[i]]
        for k,r in enumerate(rows):
            if k!=i:
                rows[k] = [(x-r[i]*z)%13 for x,z in zip(r,rows[i])]
    c = [r[-1] for r in rows]
    rest = [(v-sum(x*z for x,z in zip(c,r)))%13 for v,r in zip(y,matrix)]
    assert all(rest[i]==0 for i in frame)
    return c+[x for i,x in enumerate(rest) if i not in frame]


def emit(d):
    n = d['n']
    frame = d['wins'][0]
    prods = {tuple(k):v for k,v in d['products']}
    indices = [0,1,2]+[3+i for i in range(n) if i not in frame]
    rules = []
    for pair in combinations_with_replacement(indices,2):
        y = prods.get(pair)
        rhs = [] if y is None else [[i,x] for i,x in enumerate(project(d['affine'],frame,y)) if x]
        rules.append(rhs)
    assert sum(1+len(r) for r in rules)==d['cost']
    sizes = [b[4] for b in d['blocks']]
    print('grid',d['t'],n,sum(x>0 for x in sizes),sizes.count(1),max(sizes),
          d['calls'],d['valid'],len(d['wins']),d['cost'],frame)
    return dict(t=d['t'],frame=frame,words=[b[-1] for b in d['blocks']],rules=rules)


if __name__=='__main__':
    dest = Path(sys.argv[1])
    with (dest/'local.jsonl').open() as stream:
        tables = [emit(json.loads(line)) for line in stream]
    (dest/'rules.json').write_text(json.dumps(tables,separators=(',',':'))+'\n')
