from decimal import Decimal
import sys
from pathlib import Path

k=int(sys.argv[2])
lines=(Path(sys.argv[1])/f"c{k}").read_text().splitlines()
assert any(len(x.split())==4 and x.endswith(' 0') for x in lines)
for line in lines:
    if len(line.split())!=3:continue
    a,b,c=line.split()
    print(a,b,round(Decimal(c)*1000000)+30*(a=='fee'))
