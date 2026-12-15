"""Build only the first regularity-two table per grid for each fixed list."""
import csv
import json
from pathlib import Path
import sys

import complete as c


def construct(source,plans):
    with source.open() as stream:
        cases = [c.scan.search.Case(t,json.loads(next(stream))) for t in range(13)]
    tables = []
    for index,seq in plans.items():
        for t,case in enumerate(cases):
            a = case.n-4
            r = case.attempt(2,seq[:a])
            assert r and r['regularity']==2
            tables.append(dict(index=index,t=t,a=a,D=2,p=seq[:a],**r))
    print('construction',sum((case.work for case in cases),c.Counter()))
    return tables


def costs(dest,tables,nonzero):
    def load(src):
        with src.open() as stream:
            return list(csv.DictReader(stream))
    old = {int(r['t']):r for r in load(c.parent.parent/'multiset_degree_20261214'/'costs.csv')
           if r['D']=='2'}
    previous = {(r['index'],int(r['t'])):r for r in load(c.parent/'costs.csv')
                if r['D']=='3' and r['a']==r['old_a']}
    with (dest/'costs.csv').open('w') as out:
        w = csv.writer(out,lineterminator='\n')
        keys = ['a','terms','sum','rows','rhs','nnz']
        w.writerow(['index','t',*keys,*['old_'+k for k in keys],
                    'cubic_a','cubic_terms','cubic_rows','cubic_rhs'])
        banks = json.loads((c.parent.parent/'multiset_degree_20261214'/'formulas.json').read_text())
        for r in tables:
            t,a,idx = r['t'],r['a'],r['index']
            p = r['p']
            w.writerow([idx,t,a,sum(map(len,p)),sum(max(map(len,q)) for q in p),
                        len(r['rows']),sum(len(v) for _,v in r['rows']),
                        sum(bool(x) for _,v in r['rows'] for x in v),
                        *[old[t][k] for k in ('a','terms')],
                        sum(max(map(len,q)) for q in banks['linear'][:a]),
                        *[old[t][k] for k in ('rows','rhs')],nonzero[t],
                        *[previous[idx,t][k] for k in ('a','terms','rows','rhs')]])


if __name__=='__main__':
    source,dest = map(Path,sys.argv[1:3])
    plans = json.loads(Path(__file__).with_name('plans.json').read_text())
    tables = construct(source,{i:plans[i] for i in (sys.argv[3:] or plans)})
    c.seven.nested.save(dest,'tables.json',tables)
