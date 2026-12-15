from packing import *
import subprocess

core=A|B

def cases():
    # A positive surplus requires two small groups with no missing large
    # fiber or all three small groups when one large fiber is missing.
    for c in (0,4,512,C):
        for d in (0,8,64,D):
            for e in (0,E):
                w = c.bit_count()+d.bit_count()+2*bool(e)
                if w>2:
                    yield core|c|d|e,w-2
                if w>4:
                    for i in range(13):
                        if core>>i&1:
                            yield (core^1<<i)|c|d|e,w-4


def generate(dest,exe,out):
    masks,_=incidence(dest)
    points=sorted(masks)
    for scope,w in sorted(cases(),key=lambda p:(p[0]&core!=core,p[0])):
        z=dual([p for p in points if masks[p]&scope],10)
        data=[scope,w,scope&(A|D|E),len(next(iter(z.values()))),len(points)]
        for p in points:
            data.extend([masks[p]&scope,*z.get(p,[])])
        result=subprocess.run([exe],input=' '.join(map(str,data)),text=True,stdout=out,check=True)
        out.flush()


if __name__=='__main__':
    with open(sys.argv[3],'w') as out:
        generate(Path(sys.argv[1]),sys.argv[2],out)
