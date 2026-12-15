from scan import *
masks,_=incidence(Path(sys.argv[1]))
points=sorted(masks)
colors={}
for j,line in enumerate(Path(sys.argv[2]).read_text().splitlines()):
    for p in map(int,line.split()[1:]):
        colors[p]=j
z=dual(points,10)
w=dual(points,9)
for i,p in enumerate(points):
    print(masks[p],colors[i],*z[p],masks[p],*w[p].ljust(100,b'\0'))
