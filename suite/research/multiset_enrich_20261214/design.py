"""A common list of monomials, generated without using the targets."""
import json
from itertools import combinations
from pathlib import Path
from random import Random
import sys


def design(attempt):
    triples = sorted(tuple(sorted((i,(i+a)%13,(i+b)%13)))
                     for i in range(13) for a,b in [(1,4),(2,7)])
    assert len(set(p for w in triples for p in combinations(w,2)))==78
    pairs = [w[1:] for w in triples if w[0]==0]
    full = [w for w in triples if w[0]]
    labels = list(range(1,13))
    rng = Random(766)
    for _ in range(attempt):
        rng.shuffle(labels)
        rng.shuffle(full)
    pool = [()]+pairs+[(i,i,i) for i in range(1,13)]+full[:14]
    return [sorted(labels[j-1]-1 for j in w) for w in pool]


if __name__ == '__main__':
    dest = Path(sys.argv[1])
    chosen = design(int(sys.argv[2]))
    (dest/'list.json').write_text(json.dumps(chosen)+'\n')
    (dest/'words.bin').write_bytes(bytes(i for w in chosen for i in [len(w),*w]))
