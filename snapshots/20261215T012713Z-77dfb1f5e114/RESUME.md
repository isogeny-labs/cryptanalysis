# Resume T-852
## Goal
Improve 37–39 after #2901.
## Lead / hypothesis
Test full selections for both four-support families and the exchange at five.
## Spec
suite/research/multiset_full_interval_20261214/protocol.txt on research/multiset-full-interval-20261214, draft #2920.
## State
Parent cache at ~/work/.T797/fresh/parent from #2889. Results in /home/adamburan/work/.T852.
## Next steps
From suite/research/multiset_full_interval_20261214 follow protocol.txt. Run command below then inspect outputs.
## Runs in flight
Host wrx90, shell 1454556, /home/adamburan/work/.T852. cd ../multiset_completion_20261214;x="$w/export82";exp compute -- python3 -B - "$x" <<\PY
from pathlib import Path
from test_completion import audit,assignments,check,weight
import json,csv,sys
x=Path(sys.argv[1])
raw=json.loads((x/"raw/scaled.json").read_text())
rows=[list(map(int,line.split())) for line in (x/"assignments.txt").read_text().splitlines()]
assert assignments(raw)==rows and not check(x/"assignments.txt",19)
data=[json.loads((x/f"s{i}/scaled.json").read_text()) for i in range(12)]
assert all(d["fibers"]==raw["fibers"] for d in data)
seeds=[min(range(12),key=lambda i:weight(data[i]["forms"][j])) for j in range(57)]
(x/"seeds.txt").write_text(" ".join(map(str,seeds))+"\n")
best=[data[i]["forms"][j] for j,i in enumerate(seeds)]
assert all(weight(b)<=weight(a) for a,b in zip(raw["forms"],best,strict=True))
raw["forms"]=best
(x/"scaled.json").write_text(json.dumps(raw,separators=(",",":"))+"\n")
audit(x,x/"degree9")
assert (x/"audit.csv").read_bytes()==(x/"raw/audit.csv").read_bytes()
with (x/"degrees.csv").open() as f:
 assert [int(r["degree"]) for r in csv.DictReader(f)]==[9]*19+[10]*38
print("PASS",sum(map(weight,best[:19])),sum(map(weight,best[19:])),sum(map(weight,best)),sum(map(weight,best))+15005+1658)
PY
mkdir -p "$x/replay";cp -r "$x/raw" "$x/replay/maps";exp compute -- python3 -B ../multiset_exchange_20261214/sparse.py "$x/replay/maps" "$x/assignments.txt" 19 2000 "$x/seeds.txt";cmp "$x/scaled.json" "$x/replay/maps/scaled.json";sha256sum "$x/scaled.json"
## Stop and success conditions
Require integer replay over all scopes before publishing exclusions.
