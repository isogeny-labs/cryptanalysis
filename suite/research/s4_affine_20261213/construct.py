"""Construct symbolic systems from #2821's complete coefficient stream."""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent.parent / 's4_qbudget_20261213'))
from compact import compact, emit, parse


def build(source, policy):
    assert policy in ('direct', 'nested', 'repeat')
    print(next(source).strip()+',projection,mix,append')
    for _ in range(891):
        f = next(source).strip().split(',')
        q = int(f[10])
        rows = [parse(next(source)) for _ in range(q)]
        z, ops, append = '-', 0, 0
        if len(f[9].split(':')) == 4:
            r = int(f[8])+3
            t = r*(r+1)*(r+2)//6
            m = (t+r-1)//r
            once = (t+q+r)//(r+1)
            assert once == m+int(r*m == t and m < q)
            special = tuple(f[:2]) in {('7675', '3'), ('8059', '6')}
            if policy == 'direct':
                size = once
            else:
                size = m
                append = once-m
            if size < q:
                if policy == 'direct' or (special and policy == 'nested'):
                    z = int(special)
                else:
                    z = codes[tuple(f[:2])]
                tail = rows[size:size+append]
                rows, ops = compact(rows, size, z)
                rows.extend(tail)
            assert len(rows) == once
        f[10] = str(len(rows))
        for i in (13,14):
            f[i] = str(int(f[i])+ops)
        print(*f,z,ops,append,sep=',')
        for row in rows:
            emit(row)


if __name__ == '__main__':
    import csv
    if sys.argv[2] != "direct":
        with open(Path(__file__).resolve().parent.parent/'s4_qbudget_20261213'/'projection.csv') as table:
            codes = {(a,b):int(c) for a,b,c in csv.reader(table)}
    with open(sys.argv[1]) as source:
        build(source,sys.argv[2])
        assert not source.read()
