"""Select minimum support and then minimum degree from the complete scan."""
import csv
import json
from pathlib import Path
import sys

import scan

parent = Path(scan.search.__file__).parent


def build(dest):
    with (dest/'actions.jsonl').open() as stream:
        cases = [scan.search.Case(t,json.loads(next(stream))) for t in range(13)]
    with (dest/'scan.csv').open() as stream:
        reader = csv.reader(stream)
        next(reader)
        profile = [tuple(map(int,r[3:])) for r in reader]
    pool = list(scan.candidates())
    assert len(pool) == len(profile)
    best, quad = scan.best(cases)
    tasks = [('mono',36,dict(enumerate(best))), ('cubic',3,dict(enumerate(best))),
             ('quad',2,dict(enumerate(quad))), ('five',3,dict.fromkeys(range(13),5)),
             ('six',2,dict.fromkeys(range(13),6))]
    for t in range(13):
        for D in range(best[t],7):
            tasks.append(('single',2 if D >= quad[t] else 3,{t:D}))
    tables = []
    with (dest/'fronts.csv').open('w') as out:
        writer = csv.writer(out,lineterminator='\n')
        writer.writerow(['mode','t','D','support','degree','indices'])
        for mode,cap,goal in tasks:
            ids = [i for i,p in enumerate(pool) if max(map(len,p)) <= cap
                   and all(profile[i][t] <= D for t,D in goal.items())]
            k = ids[0]
            p = pool[k]
            degree = max(map(len,p))
            front = [i for i in ids if len(pool[i]) == len(p) and max(map(len,pool[i])) == degree]
            writer.writerow([mode,*(next(iter(goal.items())) if mode == 'single' else ('','')),len(p),degree,front])
            for t,D in goal.items():
                result = cases[t].attempt(profile[k][t],[p])
                assert result and result['regularity'] == profile[k][t]
                tables.append(dict(mode=mode,t=t,D=D,p=p,index=k,**result))
    (dest/'tables.json').write_text(json.dumps(tables,separators=(',',':'))+'\n')
    print('construction',sum((c.work for c in cases),scan.search.Counter()))
    with (parent/'costs.csv').open() as stream:
        old = {(int(r['t']),int(r['D'])):r for r in csv.DictReader(stream) if r['a']=='1'}
    with (dest/'costs.csv').open('w') as out:
        writer = csv.writer(out,lineterminator='\n')
        keys = ['raw','terms','degree','rows','rhs']
        writer.writerow(['mode','t','D','index',*keys,*['old_'+k for k in keys]])
        for r in tables:
            p = r['p']
            cols = [max(map(len,p)),len(p),r['regularity'],len(r['rows']),
                    sum(len(v) for _,v in r['rows'])]
            prev = old[r['t'],r['D']]
            writer.writerow([r['mode'],r['t'],r['D'],r['index'],*cols,*[prev[k] for k in keys]])


if __name__ == '__main__':
    build(Path(sys.argv[1]))
