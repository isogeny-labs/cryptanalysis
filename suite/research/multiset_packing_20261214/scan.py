from pathlib import Path
import sys, subprocess
sys.path.insert(0,str(Path('../multiset_scaled_20261214').resolve()))
from fit import incidence
from dual import dual, A, B, Counter
L=A|B

def run(masks,exe,out):
    points=sorted(masks)
    for t in [-1,0,1,4,5,8,10,11,12]:
        scope=L if t<0 else L^(1<<t)
        z=dual([p for p in points if masks[p]&scope],9)
        d=len(next(iter(z.values())))
        items=[len(points),d,scope]
        for p in points:
            items.extend([masks[p],*z.get(p,bytes(d))])
        report=subprocess.check_output([exe],input=' '.join(map(str,items)),text=True)
        (out/str(scope)).write_text(report)
        print(t,scope,len(z),d,report.splitlines()[-1],flush=True)

if __name__=='__main__':
    masks,_=incidence(Path(sys.argv[1]))
    print(Counter(masks.values()))
    Path(sys.argv[3]).joinpath('masks').write_text(' '.join(str(masks[p]) for p in sorted(masks)))
    run(masks,sys.argv[2],Path(sys.argv[3]))
