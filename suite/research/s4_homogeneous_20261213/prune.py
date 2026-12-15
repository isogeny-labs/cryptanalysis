"""One deterministic pass. Only accepted deletions persist."""
import sys
from pathlib import Path
from discover import candidate,screen,encode


if __name__=='__main__':
    p=candidate(6,6)
    assert encode(p)==Path('seed.txt').read_text().strip()
    for i in reversed(range(23,len(p))):
        for e in sorted(p[i]):
            if len(p[i])==1:
                break
            c=p[i].pop(e)
            if screen(p)[0]!='success':
                p[i][e]=c
        print(i,len(p[i]),flush=True)
    assert screen(p)[0]=='success'
    with Path(sys.argv[1]).open('x') as f:
        f.write(encode(p)+'\n')
