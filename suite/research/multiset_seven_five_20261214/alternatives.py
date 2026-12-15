"""Write complete alternative equation lists, retaining literal quartics."""
import csv
import json
from pathlib import Path
import sys

d = Path(sys.argv[1])
raw = (d/'quartics.bin').read_bytes()
rows = []
with (d/'mixed.csv').open() as report, (d/'mixed.bin').open('rb') as f:
    for r in csv.DictReader(report):
        t = int(r['t'])
        block = [list(f.read(455).rstrip(b'\0')) for _ in range(int(r['count']))]
        q = list(raw[35*t:35*t+35]) if int(r['quadratic'])==0 else []
        rows.append(dict(t=t,cuts=block,elementary_quartic=q))
    assert not f.read(1)
(d/'alternatives.json').write_text('[\n'+',\n'.join(json.dumps(r,separators=(',',':')) for r in rows)+'\n]\n')
