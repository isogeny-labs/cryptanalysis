"""Shared graph input and symbolic change of basis, independent of fibers."""
from collections import Counter
from itertools import combinations_with_replacement as words, permutations, product
import json
from math import prod
from pathlib import Path
import sys

dest = Path(sys.argv[1])
data = json.loads(Path('../multiset_grid_degree_20261214/witnesses.json').read_text())
forms, = [r['forms'] for r in data if r['width']==7]
pool = [w for d in (2,3) for w in words(range(3),d)]
rows = []
for x,y,z in words(range(13),3):
    a = [(x+y+z)%13,(x*y+x*z+y*z)%13,x*y*z%13]
    values = [prod(a[i] for i in w)%13 for w in pool]
    rows.append(a+[sum(u*v for u,v in zip(f,values))%13 for f in forms])
sys.stdout.buffer.write(b'draw7 6 7\n'+b''.join(bytes(col) for col in zip(*rows)))

# The leaders of elementary monomials are distinct and monic.
alphabet = [[(1,0,0),(0,1,0),(0,0,1)],[(1,1,0),(1,0,1),(0,1,1)],[(1,1,1)]]
expansions = {}
for d in range(5):
    for w in words(range(3),d):
        a = Counter(tuple(map(sum,zip(*factors))) if factors else (0,0,0)
                    for factors in product(*(alphabet[i] for i in w)))
        assert a[max(a)]==1 and max(a) not in expansions
        expansions[max(a)] = (len(expansions),a)
with (dest/'map.bin').open('wb') as out:
    for e in words(range(5),3):
        a = dict.fromkeys(set(permutations(e)),1)
        v = bytearray(35)
        while a:
            lead = max(a)
            i,b = expansions[lead]
            c = v[i] = a[lead]
            for k,m in b.items():
                a[k] = (a.get(k,0)-c*m)%13
                if not a[k]:
                    del a[k]
        out.write(v)
