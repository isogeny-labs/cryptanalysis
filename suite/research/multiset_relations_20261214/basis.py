"""Change only the equations. Columns are coefficient vectors in the affine basis."""
from collections import Counter
import csv
import json
from pathlib import Path
import subprocess
import sys

parent = Path(__file__).resolve().parent.parent/'multiset_frontier_20261214'
sys.path.insert(0,str(parent))
import complete
import construct
import fixed
from test_frontier import digest, read

INV = [0]+[pow(i,-1,13) for i in range(1,13)]


def inputs(dest):
    source = dest/'actions.jsonl'
    tables = construct.construct(source,read(parent/'plans.json'))
    assert digest(tables)==(parent/'outputs.sha256').read_text().splitlines()[3].split()[0]
    with source.open() as stream:
        data = [json.loads(next(stream)) for _ in range(13)]
    base = Path(fixed.__file__).parent
    banks = read(base/'formulas.json')
    refs,_ = fixed.apply(data,banks)
    assert digest(refs)==(base/'outputs.sha256').read_text().splitlines()[1].split()[0]
    for r in refs:
        if r['D']==2:
            tables.append(dict(r,index='linear',p=banks['linear'][:r['a']]))
    return tables


def compress(cols):
    tiny = []
    seen = {}
    for j,v in enumerate(cols):
        lead = next((c for c in v if c),0)
        if not lead:
            tiny.append({j:1})
            continue
        a = INV[lead]
        key = bytes(x*a%13 for x in v)
        if key in seen:
            i,b = seen[key]
            tiny.append({i:13-b,j:a})
        else:
            seen[key] = j,a
    return tiny,[j for j,_ in seen.values()]


def collisions(exe,cols,ids):
    data = bytes([len(cols[0])])+b''.join(bytes(cols[j]) for j in ids)
    raw = subprocess.check_output([str(exe)],input=data)
    for line in raw.splitlines():
        r = {}
        it = iter(map(int,line.split()))
        for i,c in zip(it,it):
            j = ids[i]
            r[j] = (r.get(j,0)+c)%13
        yield {j:x for j,x in r.items() if x}


# One byte per coordinate, kept reduced between elimination steps.
# Adding a scaled vector gives at most 12+12*12=156 per byte.
RED = bytes(j%13 for j in range(256))
MUL = [bytes(c*j%13 for j in range(256)) for c in range(13)]


def reduce_vector(piv,raw,limit):
    v = int.from_bytes(raw,'little')
    while v:
        j = ((v & -v).bit_length()-1)//8
        if j>=limit:
            break
        a = (v>>(8*j))&255
        if j not in piv:
            piv[j] = int.from_bytes(raw.translate(MUL[INV[a]]),'little')
            return None
        v += (13-a)*piv[j]
        raw = v.to_bytes(len(raw),'little').translate(RED)
        v = int.from_bytes(raw,'little')
    return raw


def alternatives(cols,ids,table):
    # A dependent column gives one relation in the basis so far. Sort
    # by exponent patterns so words with common factors enter together.
    from itertools import permutations
    names = ['', '0','1','2']+[next(iter(p)) for p in table['p']]
    names += [names[i+1]+names[j+1] for (i,j),_ in table['rows']]
    powers = {i:tuple(names[i].count(d) for d in '012') for i in ids}
    n = len(cols[0])
    for order in permutations(range(3)):
        for sign in (1,-1):
            def key(i):
                return tuple(sign*powers[i][j] for j in order)
            piv = {}
            keep = []
            for i in sorted(ids,key=key):
                # Track the expansion in the selected columns and one new slot.
                row = bytearray(cols[i])+bytearray(n+1)
                row[n+len(keep)] = 1
                reduced = reduce_vector(piv,row,n)
                if reduced is None:
                    keep.append(i)
                else:
                    yield {j:c for j,c in zip(keep+[i],reduced[n:]) if c}
            assert len(keep)==n


def select(candidates,ids,n):
    positions = {v:k for k,v in enumerate(ids[n:])}
    width = len(positions)
    piv = {}
    for r in sorted(candidates,key=len):
        trial = bytearray(width)
        for j,c in r.items():
            if j>=n:
                trial[positions[j]] = c
        if reduce_vector(piv,trial,width) is None:
            yield r
            if len(piv)==width:
                break
    assert len(piv)==width


def polish(exe,rows,ids):
    pos = {j:i for i,j in enumerate(ids)}
    width = len(ids)
    data = bytearray(width*len(rows))
    for i,row in enumerate(rows):
        for j,c in row.items():
            data[i*width+pos[j]] = c
    out = subprocess.check_output([str(exe)],input=width.to_bytes(2,'little')+data)
    assert len(out)==len(data)
    return [{ids[j]:c for j,c in enumerate(out[i:i+width]) if c}
            for i in range(0,len(out),width)]


def solve(exe,table):
    n = len(table['tails'])
    m = len(table['rows'])
    cols = [[int(i==j) for j in range(n)] for i in range(n)]
    cols.extend(v for _,v in table['rows'])
    tiny,ids = compress(cols)
    candidates = list(collisions(exe,cols,ids))
    raw_count = len(candidates)
    simple = sum(map(len,tiny))
    for j in ids[n:]:
        r = {i:13-c for i,c in enumerate(cols[j]) if c}
        r[j]=1
        candidates.append(r)
        simple += len(r)
    stage = sum(map(len,tiny))+sum(map(len,select(candidates,ids,n)))
    candidates.extend(alternatives(cols,ids,table))
    chosen = list(select(candidates,ids,n))
    ordered = sum(map(len,tiny))+sum(map(len,chosen))
    rows = tiny+polish(exe.with_name('polish'),chosen,ids)
    assert len(rows)==m
    hist = Counter(map(len,rows))
    ranks = [sum(hist[k] for k in range(1,j+1)) for j in range(1,5)]
    lower = 5*m-sum(ranks)
    old = m+sum(bool(c) for v in cols[n:] for c in v)
    result = [n,m,len(ids),raw_count,*ranks,lower,old,simple,stage,ordered,sum(map(len,rows))]
    return rows,result,tiny+chosen


def run(dest):
    data,intermediate = [],[]
    with (dest/'costs.csv').open('w') as out:
        writer = csv.writer(out,lineterminator='\n')
        writer.writerow('plan t n m classes collisions r1 r2 r3 r4 lower old simple stage ordered new'.split())
        for table in inputs(dest):
            rows,result,before = solve(dest/'short',table)
            writer.writerow([table['index'],table['t'],*result])
            data.append([sorted(r.items()) for r in rows])
            intermediate.append([sorted(r.items()) for r in before])
    complete.seven.nested.save(dest,'ordered.json',intermediate)
    complete.seven.nested.save(dest,'rows.json',data)


if __name__=='__main__':
    run(Path(sys.argv[1]))
