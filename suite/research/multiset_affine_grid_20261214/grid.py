"""Evaluate only the unrestricted grid and symmetric orbit basis."""
import json
from itertools import combinations_with_replacement as words, permutations
from math import prod
from pathlib import Path
import sys


def generate(dest):
    forms = json.loads(Path('../multiset_quadratic_grid_20261214/forms.json').read_text())
    pool = [w for k in range(2,7) for w in words(range(3),k)]
    orbits = [set(permutations(w)) for w in words(range(5),3)]
    with (dest/'values.bin').open('wb') as stream:
        for x,y,z in words(range(13),3):
            p = [(x+y+z)%13,(x*y+y*z+z*x)%13,x*y*z%13]
            v = [prod(p[i] for i in w)%13 for w in pool]
            p.extend(sum(a*b for a,b in zip(v,f))%13 for f in forms)
            stream.write(bytes(a*b%13 for a,b in words([1]+p,2)))
            stream.write(bytes(sum(x**i*y**j*z**k for i,j,k in orb)%13 for orb in orbits))


if __name__=='__main__':
    generate(Path(sys.argv[1]))
