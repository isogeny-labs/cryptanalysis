"""Compare independent emissions on the fixed panel, including all field preparation."""
import csv
from hashlib import sha256
from pathlib import Path
import sys

P=Path('../s4_factorgrid_20261213')
OLD=P.parent/'s4_associators_20261213'


def rows(path,pin):
    data=path.read_bytes()
    assert sha256(data).hexdigest()==pin
    return list(csv.DictReader(data.decode().splitlines()))


def stats(p):
    data=list(csv.reader(p.with_suffix('.stats').read_text().splitlines()))
    n=int(data.pop()[1])
    usage=list(map(int,data.pop()[1:]))
    costs={k:tuple(map(int,v)) for k,*v in data}
    assert len(costs)==len(data)
    return n,usage,costs


def panel(root):
    base=rows(P/'costs.csv','d56c60fe3b372260286b6c57c577bd849e7d964e8a5a134993102b4ba57c0028')
    original=rows(OLD/'costs.csv','03ac5d9efbfb7840ae3ae3f137702c9d3ec070e5e002cdabee6451e2969cb510')
    with (root/'costs.csv').open('w') as f:
        print('mask,t,n,monomials,terms,roots,keys,probes,largest,peak,live,project_mul,project_add,emit_mul,emit_add,mul,add,inv',file=f)
        for b,r in zip(base,original,strict=True):
            m,t=int(b['mask']),int(b['t'])
            p=root/f'{m}-{t}'
            n,usage,costs=stats(p)
            assert int(b['n'])==n and all(b[k]==r[k] for k in ('mask','t','n'))
            assert sha256(p.with_suffix('.table').read_bytes()).hexdigest()==r['table_sha256']
            assert sha256(p.with_suffix('.cert').read_bytes()).hexdigest()==b['cert_sha256']
            for s in 'node quartic rem image reduce actions powers basis'.split():
                summed=tuple(map(sum,zip(*(v for k,v in costs.items() if k.split('-')[0]==s))))
                assert summed==tuple(int(b[s+'_'+v]) for v in ('mul','add','inv'))
            assert costs['project'][2]==costs['emit'][2]==0
            print(m,t,n,*usage,*costs['project'][:2],*costs['emit'][:2],*map(sum,zip(*costs.values())),sep=',',file=f)


if __name__=='__main__':panel(Path(sys.argv[1]))
