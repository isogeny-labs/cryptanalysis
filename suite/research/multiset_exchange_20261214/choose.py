from pathlib import Path
import json
import sys

root=Path(sys.argv[1])
all_forms=[json.loads((root/str(i)/'scaled.json').read_text()) for i in range(int(sys.argv[2]))]
assert all(v['fibers']==all_forms[0]['fibers'] for v in all_forms)
def count(v):
    return len(v)-v.count(0)
seeds=[]
for j,variants in enumerate(zip(*(v['forms'] for v in all_forms),strict=True)):
    seed=min(range(len(variants)),key=lambda i:count(variants[i]))
    seeds.append(seed)
    all_forms[0]['forms'][j]=variants[seed]
(root/'seeds.txt').write_text(' '.join(map(str,seeds))+'\n')
(root/'scaled.json').write_text(json.dumps(all_forms[0],separators=(',',':'))+'\n')
print(root,sum(map(count,all_forms[0]['forms'])))
