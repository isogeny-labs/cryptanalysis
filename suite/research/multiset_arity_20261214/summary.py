import csv
import sys
from collections import defaultdict

groups = defaultdict(list)
with open(sys.argv[1]) as stream:
    for r in csv.DictReader(stream):
        groups[r['d']].append(r)
        if r['old_bytes']:
            groups['matched'].append(r)
assert len(groups['matched']) == 100
print('d,cases,empty,singleton,c2,c3,c4,max_s,max_rows,bytes,add,mul,neg,inv')
for key in ['1','2','3','4','5','6','matched','parent']:
    rows = groups['matched' if key == 'parent' else key]
    prefix = 'old_' if key == 'parent' else ''
    print(key, len(rows), *(sum(r['n'] == i for r in rows) for i in '01'),
          *(sum(r['closure'] == i for r in rows) for i in '234'),
          *(max(int(r[k]) for r in rows) for k in ('s', 'rows')),
          *(sum(int(r[prefix+k]) for r in rows) for k in 'bytes add mul neg inv'.split()),
          sep=',')
