"""Recover the incidence masks from the primitive quotient coordinates."""
from collections import Counter
import json
from pathlib import Path
import sys


def incidence(dest):
    masks = Counter()
    sizes = []
    for t,record in enumerate(json.loads((dest/'changes.json').read_text())):
        rows = record['pure']['backward'][1:4]
        n = len(rows[0])
        sizes.append(n)
        for i in range(n):
            point = tuple((r[0]+(r[i] if i else 0))%13 for r in rows)
            masks[point] |= 1<<t
    return masks,sizes


if __name__=='__main__':
    masks,sizes = incidence(Path(sys.argv[1]))
    counts = Counter(masks.values())
    print(sizes,len(masks),len(counts),Counter(m.bit_count() for m in masks.values()))
    print([counts[1<<i] for i in range(13)])
    print(counts.most_common(35))
