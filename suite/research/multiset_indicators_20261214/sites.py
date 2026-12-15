"""Enumerate the exact parent zero set without importing its search stack."""
import ast
from itertools import combinations_with_replacement
from pathlib import Path


def zeros(t):
    def triple(x, y):
        return (x-y)**2, -2*(x+y)*(x*y+1)-4, (x*y-1)**2-4*(x+y)

    for x, y, z in combinations_with_replacement(range(13), 3):
        a, b, c = triple(x, y)
        d, e, f = triple(z, t)
        if ((a*f-c*d)**2-(a*e-b*d)*(b*f-c*e)) % 13 == 0:
            yield (1 << x) | (1 << y) | (1 << z), ((x+y+z) % 13,
                                                    (x*y+y*z+x*z) % 13, x*y*z % 13)


def grids():
    tree = ast.parse(Path('../multiset_cubic_20261214/s4.py').read_text())
    local = ast.parse(Path(__file__).read_text())
    def definition(tree):
        node, = [x for x in tree.body if isinstance(x, ast.FunctionDef) and x.name == 'zeros']
        return ast.dump(node)
    assert definition(tree) == definition(local)
    return [[p for _, p in zeros(t)] for t in range(13)]


if __name__ == '__main__':
    for pts in grids():
        print(len(pts))
        for p in pts:
            print(*p)
