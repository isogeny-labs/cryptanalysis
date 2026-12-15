"""Full-grid supplemental control, with the #2848 dimension digest."""
import csv
import hashlib
from itertools import combinations_with_replacement
from pathlib import Path
import sys

from test_cubic import audit, bound, cubic, field, old


def zeros(t):
    def triple(x, y):
        return (x-y)**2, -2*(x+y)*(x*y+1)-4, (x*y-1)**2-4*(x+y)

    for x, y, z in combinations_with_replacement(range(13), 3):
        a, b, c = triple(x, y)
        d, e, f = triple(z, t)
        if ((a*f-c*d)**2-(a*e-b*d)*(b*f-c*e)) % 13 == 0:
            yield (1 << x) | (1 << y) | (1 << z), ((x+y+z) % 13,
                                                    (x*y+y*z+x*z) % 13, x*y*z % 13)


def main(dest):
    k, f = field(13), old.Field(13)
    digest = hashlib.sha256(b'mask,t,n\n')
    rows = []
    for t in range(13):
        roots = list(zeros(t))
        for mask in range(1, 8192):
            n = sum(need & mask == need for need, _ in roots)
            digest.update(f'{mask},{t},{n}\n'.encode())
        pts = [x for _, x in roots]
        assert n == len(pts)
        table = cubic.construct(k, 3, pts)
        rank = f.rank([[1, *x] for x in pts])
        s = 4+n-rank
        old_rows = s*(s-1)//2
        count, size = audit(f, pts, 3, table)
        rows.append([t,n,rank,bound(f, pts),n-rank,table['a'],table['regularity'],
                     old_rows,count,s*(s+old_rows),size,n*table['a']])
    expected = Path('../s4_orbitbase_20261214/outputs.sha256').read_text().splitlines()
    assert digest.hexdigest()+'  dims.csv' in expected
    with (dest/'s4.csv').open('w') as stream:
        writer = csv.writer(stream, lineterminator='\n')
        writer.writerow('t n k bound old_aux aux reg old_rows rows old_bytes bytes labels'.split())
        writer.writerows(rows)
    print('s4 totals', [sum(col) for col in list(zip(*rows))[7:]])


if __name__ == '__main__':
    main(Path(sys.argv[1]))
