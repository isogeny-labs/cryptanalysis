"""Build the unchanged input columns, including the pinned frame complement."""
import hashlib
import json
from itertools import combinations_with_replacement as words
from math import prod
from pathlib import Path
import sys

frame = [0,1,2,3,4,5,6,13,14,15,16,17,18,25,26,27,28,29,36,37,38,39,71,47,48,55,56,63,107,93]
pinned = Path('../multiset_affine_grid_20261214/outputs.sha256').read_text().split()[0]
assert hashlib.sha256((' '.join(map(str,frame))+' \n').encode()).hexdigest()==pinned
forms = json.loads(Path('../multiset_quadratic_grid_20261214/forms.json').read_text())
pool = [w for k in range(2,7) for w in words(range(3),k)]
rows = []
for x,y,z in words(range(13),3):
    p = [(x+y+z)%13,(x*y+y*z+z*x)%13,x*y*z%13]
    v = [prod(p[i] for i in w)%13 for w in pool]
    rows.append(p+[sum(a*b for a,b in zip(v,f))%13 for f in forms])
for col in zip(*rows):
    sys.stdout.buffer.write(bytes(col))
for i in range(455):
    if i not in frame:
        sys.stdout.buffer.write(bytes(i==j for j in range(455)))
