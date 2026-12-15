"""Package the common rules and symbolic cuts without evaluating a fiber."""
import csv
from itertools import combinations_with_replacement as words
import json
from pathlib import Path
import sys

d = Path(sys.argv[1])
basis,common = [],[]
with (d/'draw7.bin').open('rb') as f, (d/'draw7.sel').open('rb') as s:
    for degree in range(7):
        for w in words(range(7),degree):
            if f.read(1)==b'\1':
                basis.append(w)
            else:
                tail = f.read(455).rstrip(b'\0')
                if s.read(1)==b'\1':
                    common.append([w,list(tail)])
    assert not f.read(1) and not s.read(1)
assert len(basis)==455 and len(common)==127
(d/'common.json').write_text(json.dumps(dict(basis=basis,rules=common),separators=(',',':'))+'\n')
rows = []
with (d/'results.csv').open() as report, (d/'cuts.bin').open('rb') as cuts, (d/'normal.bin').open('rb') as normal:
    for r in csv.DictReader(report):
        block = [list(cuts.read(455).rstrip(b'\0')) for _ in range(int(r['count']))]
        rows.append(dict(t=int(r['t']),cuts=block,normal=list(normal.read(455).rstrip(b'\0'))))
    assert not cuts.read(1) and not normal.read(1)
(d/'equations.json').write_text('[\n'+',\n'.join(json.dumps(r,separators=(',',':')) for r in rows)+'\n]\n')
