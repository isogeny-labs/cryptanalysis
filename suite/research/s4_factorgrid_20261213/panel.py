"""Canonical byte and support receipts. Prices of reusable components stay separate."""
import csv
from hashlib import sha256
from pathlib import Path
import sys

STAGES='node quartic rem image reduce actions powers basis emit'.split()
P=Path('../s4_associators_20261213')


def read(root,m,t):
    p=root/f'{m}-{t}'
    rows=list(csv.reader(p.with_suffix('.stats').read_text().splitlines()))
    n=int(rows.pop()[1])
    data={k:tuple(map(int,v)) for k,*v in rows}
    assert len(data)==len(rows)
    return n,data


def panel(root):
    raw=(P/'costs.csv').read_bytes()
    assert sha256(raw).hexdigest()=='03ac5d9efbfb7840ae3ae3f137702c9d3ec070e5e002cdabee6451e2969cb510'
    used={}
    with (root/'costs.csv').open('w') as out:
        print('mask,t,n,'+','.join(s+'_'+k for s in STAGES for k in ('mul','add','inv'))+',cert_sha256',file=out)
        for r in csv.DictReader(raw.decode().splitlines()):
            m,t=int(r['mask']),int(r['t'])
            p=root/f'{m}-{t}'
            n,data=read(root,m,t)
            assert int(r['n'])==n
            assert sha256(p.with_suffix('.table').read_bytes()).hexdigest()==r['table_sha256'],(m,t)
            totals={s:[0]*3 for s in STAGES}
            for key,v in data.items():
                s=key.split('-')[0]
                for i,x in enumerate(v):totals[s][i]+=x
                cache=(key,None if s=='node' else t,m if s in ('basis','emit') else None)
                assert used.setdefault(cache,v)==v
            print(m,t,n,*(x for s in STAGES for x in totals[s]),sha256(p.with_suffix('.cert').read_bytes()).hexdigest(),sep=',',file=out)
    print('cached',*map(sum,zip(*used.values())))


if __name__=='__main__':panel(Path(sys.argv[1]))
