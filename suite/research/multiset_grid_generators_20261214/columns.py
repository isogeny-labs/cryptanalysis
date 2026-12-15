"""Build columns from the pinned forms in lex site order."""
import json
from itertools import combinations_with_replacement as words
from pathlib import Path
import sys

sys.path.insert(0,str(Path('../multiset_grid_width_20261214').resolve()))
from test_grid_width import coordinates, evaluate

original,off = coordinates()
pool = [w for degree in range(2,13) for w in words(range(3),degree)]
elem = [evaluate(w,original[:3],[]) for w in pool]
rows = list(zip(*elem[:80]))
cases = json.loads(Path('../multiset_grid_degree_20261214/witnesses.json').read_text())
stream = sys.stdout.buffer


def emit(name,cap,cols):
    stream.write(f'{name} {cap} {len(cols)}\n'.encode())
    stream.write(b''.join(cols))


for r in cases:
    cols = original[:3]+[bytes(sum(a*b for a,b in zip(row,f))%13 for row in rows)
                        for f in r['forms']]
    emit(r['tag']+str(r['width']),len(r['ranks']),cols)
    if r['width']==29:
        prefix = cols
        graded = [elem[i] for i in r['extension']]
emit('indicator',2,prefix+original[29:])
emit('graded',2,prefix+graded)
