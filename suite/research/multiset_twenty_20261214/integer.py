from pathlib import Path
from decimal import Decimal
import sys
for line in Path(sys.argv[1]).read_text().splitlines():
    parts=line.split()
    if len(parts)!=3:continue
    a,b,c=parts
    print(a,b,round(Decimal(c)*1000000)+30*(a=='fee'))
