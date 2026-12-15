from pathlib import Path
import sys
sys.path.insert(0,str(Path('../multiset_packing_20261214').resolve()))
import test_packing as p

w=Path(sys.argv[1]).resolve()
p.BIN=w
points,m=p.domains()
(w/'masks').write_text(' '.join(map(str,m)))
for deg,name in [(9,'nine'),(10,'ten')]:
    z=p.checks(points,deg)
    d=len(z[points[0]])
    assert d<=100 if deg==9 else d==45
    with (w/(name+".partial")).open('w') as f:
        for r,x in zip(m,points):
            row=[r,*z[x],*bytes(100-d)] if deg==9 else [r,0,*z[x]]
            print(*row,file=f)
    (w/(name+".partial")).replace(w/name)
p.tables(w,points,m)
