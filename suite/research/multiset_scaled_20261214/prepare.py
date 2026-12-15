from fit import *
masks,_=incidence(Path(sys.argv[1]))
colors=palette(masks)
sites=sorted(masks)
z=dual(sites,10)
assert len(sites)==295 and len(z[sites[0]])==45
for p in sites:
    print(masks[p],next(i for i,c in enumerate(colors) if p in c.values()),*z[p])
