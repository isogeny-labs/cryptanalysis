"""Build prefix tables solely from the coefficient actions and selected words."""
import csv
import json
from pathlib import Path
import sys
import nested


def construct(cases,plans):
    tables = []
    for mode,seq in plans.items():
        for a in range(1,4):
            for t,case in enumerate(cases):
                D = nested.target(a,t)
                result = case.attempt(D,seq[:a])
                assert result and result['regularity']==D
                tables.append(dict(mode=mode,t=t,a=a,D=D,p=seq[:a],**result))
    return tables


def costs(dest,tables):
    with (nested.prior.parent/'multiset_degree_20261214'/'costs.csv').open() as src:
        degree = {(int(r['t']),int(r['D'])):r for r in csv.DictReader(src)}
    with (nested.prior/'costs.csv').open() as src:
        sparse = {int(r['t']):r for r in csv.DictReader(src) if r['mode']=='mono'}
    with (dest/'costs.csv').open('w') as out:
        w = csv.writer(out,lineterminator='\n')
        w.writerow('mode t a D raw terms rows rhs prev_a prev_raw prev_terms prev_rows prev_rhs first_D first_rows first_rhs'.split())
        for r in tables:
            t,D,p = r['t'],r['D'],r['p']
            keys = ['a','raw','terms','rows','rhs']
            w.writerow([r['mode'],t,r['a'],D,max(len(u) for q in p for u in q),sum(map(len,p)),
                        len(r['rows']),sum(len(v) for _,v in r['rows']),
                        *[degree[t,D][k] for k in keys],
                        *[sparse[t][k] for k in ('degree','rows','rhs')]])


def build(dest):
    result = json.loads((dest/'winners.json').read_text())
    cases = nested.inputs(dest)
    # Each distinct prefix needs to be constructed only once per grid.
    cache = {}
    with (dest/'sizes.csv').open('w') as out:
        w = csv.writer(out,lineterminator='\n')
        w.writerow('x y z rows1 rhs1 rows2 rhs2 rows3 rhs3'.split())
        for seq in result['triples']:
            sizes = []
            for a in range(1,4):
                key = tuple(seq[:a])
                if key not in cache:
                    count = size = 0
                    for t,c in enumerate(cases):
                        D = nested.target(a,t)
                        r = c.attempt(D,[{u:1} for u in key])
                        assert r and r['regularity']==D
                        count += len(r['rows'])
                        size += sum(len(v) for _,v in r['rows'])
                    cache[key] = count,size
                sizes.extend(cache[key])
            w.writerow([*seq,*sizes])
    print('cost survey',len(cache),sum((c.work for c in cases),nested.scan.search.Counter()))
    cases = nested.inputs(dest)
    first = result['triples'][0]
    def size(seq):
        return sum(cache[tuple(seq[:a])][1] for a in range(1,4))
    best = min(result['triples'],key=size)
    plans = dict(mono=[{u:1} for u in first],strict=result['strict'],
                 compact=[{u:1} for u in best])
    tables = construct(cases,plans)
    print('selected',plans,sum((c.work for c in cases),nested.scan.search.Counter()))
    nested.save(dest,'tables.json',tables)
    costs(dest,tables)


if __name__=='__main__':
    build(Path(sys.argv[1]))
