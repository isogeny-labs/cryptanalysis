"""Use the pinned shortlist without any candidate rank search."""
import csv
import json
from pathlib import Path
import sys

import scan


def apply(source, output):
    with source.open() as stream:
        cases = [scan.search.Case(t,json.loads(next(stream))) for t in range(13)]
    with Path(__file__).with_name('costs.csv').open() as stream:
        plan = list(csv.DictReader(stream))
    selected = {1:{'01':1}, 2:{'02':1}, 6:{'000':1}, 9:{'011':1}, 10:{'012':1},
                17:{'0001':1}, 2193:{'00':1,'01':1}, 2409:{'00':1,'011':1}}
    tables = []
    for row in plan:
        t,D,k = map(int,(row['t'],row['D'],row['index']))
        p = selected[k]
        result = cases[t].attempt(D,[p])
        if result is None:
            raise ValueError('published choice does not span')
        tables.append(dict(mode=row['mode'],t=t,D=D,p=p,index=k,**result))
    output.write_text(json.dumps(tables,separators=(',',':'))+'\n')


if __name__=='__main__':
    apply(*map(Path,sys.argv[1:]))
