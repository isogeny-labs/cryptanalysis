"""Exact row reuse model for the three-parameter matched panel."""
import csv
from pathlib import Path
import sys


def rows(path):
    with path.open() as f:return list(csv.DictReader(f))


def cache(root):
    grid={int(r['mask']):r for r in rows(root/'grid.csv')}
    q={(int(r['w']),int(r['t'])):r for r in rows(root/'quartic.csv')}
    old=rows(Path('../s4_associators_20261213/costs.csv'))
    used={}
    for r in old:
        m,t=int(r['mask']),int(r['t'])
        g,b=grid[m],q[m.bit_count(),t]
        assert int(g['mul'])+int(b['mul'])==int(r['base_mul'])
        used['grid',m]=g
        used['q',t]=q[13,t]
    base=sum(int(r['mul']) for r in used.values())
    count=sum(int(r['rows']) for r in used.values())
    print('parent_cached',base,base+2*count,count)
    direct=rows(Path('costs.csv'))
    for d in ('mul','add','inv'):
        total=sum(int(v) for r in direct for k,v in r.items() if k.endswith('_'+d))
        saved=sum(int(r['node_'+d]) for r in direct if r['t']!='0')
        saved+=sum(int(r['quartic_'+d]) for r in direct if r['mask']!='1')
        print('direct_cached',d,total-saved)


if __name__=='__main__':cache(Path(sys.argv[1]))
