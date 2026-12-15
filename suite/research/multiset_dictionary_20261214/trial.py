from dictionary import *
from color import columns
from construct import Space

masks,sizes = incidence(Path(sys.argv[1]))
for core in [7475,7475-1,7475-2,7475-16,7475-1024]:
    for extra in [128,516,516+128,516+72,516+72+128,4+128,512+128,4+72,4+72+128,72+128,516+8,516+8+128]:
        scope = core|extra
        pts = sorted(p for p,m in masks.items() if m&scope)
        s = Space()
        h = []
        for i,v in enumerate(columns(pts),1):
            s.insert(v)
            if i in (286,364):
                h.append(len(pts)-len(s.p))
            if i==364:
                break
        print(core,extra,len(pts),*h,flush=True)
