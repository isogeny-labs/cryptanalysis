"""Build prefixes for any published plan from #2852 coefficient actions."""
import csv
import json
from pathlib import Path
import sys
import seven


def construct(source,plans):
    with source.open() as stream:
        cases = [seven.scan.search.Case(t,json.loads(next(stream))) for t in range(13)]
    tables = []
    for index,seq in plans.items():
        for a in range(1,8):
            for t,c in enumerate(cases):
                D = seven.target(t,a)
                r = c.attempt(D,seq[:a])
                assert r and r['regularity']==D
                tables.append(dict(index=index,t=t,a=a,D=D,p=seq[:a],**r))
    print('construction',sum((c.work for c in cases),seven.scan.search.Counter()))
    return tables


def costs(dest,tables):
    with (seven.parent.parent/'multiset_degree_20261214'/'costs.csv').open() as src:
        old = {(int(r['t']),int(r['D'])):r for r in csv.DictReader(src)}
    with (seven.parent/'costs.csv').open() as src:
        prior = {(int(r['t']),int(r['a'])):r for r in csv.DictReader(src) if r['mode']=='mono'}
    with (dest/'costs.csv').open('w') as out:
        w = csv.writer(out,lineterminator='\n')
        keys = ['a','raw','terms','rows','rhs']
        w.writerow(['index','t','D',*keys,*['old_'+k for k in keys],'prior_a','prior_D','prior_rows','prior_rhs'])
        for r in tables:
            t,a,D,p = r['t'],r['a'],r['D'],r['p']
            w.writerow([r['index'],t,D,a,max(len(u) for q in p for u in q),sum(map(len,p)),
                        len(r['rows']),sum(len(v) for _,v in r['rows']),
                        *[old[t,D][k] for k in keys],
                        *[prior[t,min(a,3)][k] for k in ('a','D','rows','rhs')]])


if __name__=='__main__':
    source,dest = map(Path,sys.argv[1:3])
    plans = json.loads(Path(__file__).with_name('selected.json').read_text())
    chosen = sys.argv[3:] or ['6','8','deg23','deg22']
    tables = construct(source,{i:plans[i] for i in chosen})
    seven.nested.save(dest,'tables.json',tables)
    costs(dest,tables)
