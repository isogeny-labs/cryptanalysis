import csv
from pathlib import Path
import sys

d = Path(sys.argv[1])
with Path('../multiset_falls_20261214/profiles.csv').open() as f:
    needed = {int(r['t']):int(r['r3']) for r in csv.DictReader(f) if r['cap']=='6'}
with (d/'ranks.csv').open() as f:
    rows = {(int(r['t']),int(r['k'])):r for r in csv.DictReader(f)}
bad = []
for t,m in needed.items():
    for cap,size in [(4,13),(5,91)]:
        k = (m+size-1)//size
        rank = int(rows[t,k][f'd{cap}'])
        if rank!=m:
            bad.append((t,cap,rank,m))
print('attempt',sys.argv[2],'misses',bad)
sys.exit(int(bool(bad)))
