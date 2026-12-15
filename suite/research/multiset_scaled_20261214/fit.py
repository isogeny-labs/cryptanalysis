"""Find nonzero heights in the restricted kernel of the evaluation checks."""
import sys
from pathlib import Path
from functools import lru_cache

sys.path.insert(0,str(Path('../multiset_dictionary_20261214').resolve()))
from dictionary import incidence, palette, bits
from dual import dual
from construct import relations


def height(z,sites):
    basis = list(relations([z[p] for p in sites]))
    v = bytes(len(sites))
    for b in basis:
        for k in range(1,13):
            candidate = bytes((x+k*y)%13 for x,y in zip(v,b))
            if all(c or not (x or y) for c,x,y in zip(candidate,v,b)):
                v = candidate
                break
    if not all(v):
        return None
    return v


class Model:
    def __init__(self,masks):
        self.masks = masks

    @lru_cache(None)
    def checks(self,scope):
        return dual(sorted(p for p,m in self.masks.items() if m&scope),10)

    def fit(self,c):
        sites = sorted(set(c.values()))
        return height(self.checks(bits(*c)),sites)


if __name__=='__main__':
    masks,_ = incidence(Path(sys.argv[1]))
    model = Model(masks)
    for j,c in enumerate(palette(masks)):
        if j:
            z = model.checks(bits(*c))
            print(j,bits(*c),len(next(iter(z.values()))),int(bool(model.fit(c))),*[masks[p] for p in sorted(set(c.values()))])
