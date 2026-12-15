# Resume T-854
## Goal
Improve 37–39 after #2920.
## Lead / hypothesis
Check both allocations of the last miss and test subsequent endpoints.
## Spec
suite/research/multiset_one_miss_20261214/protocol.txt on research/multiset-one-miss-20261214, draft #2923.
## State
Parent cache at ~/work/.T797/fresh/parent from #2889. Results in /home/adamburan/work/.T854.
## Next steps
From suite/research/multiset_one_miss_20261214 follow protocol.txt. Run command below then inspect outputs.
## Runs in flight
Host wrx90, shell 1684831, /home/adamburan/work/.T854. cd "$w";exp compute -- python3 -B - <<\PY
exec(open("core.py").read().split("for f in")[0])
m=list(map(int,Path("../.T816/p/masks").read_text().split()))
for f in range(6,12):
 rowsf=[(set(map(int,r["pack"].split())),int(r["n"])) for r in rows if int(r["lo"])<=f<=int(r["hi"])]
 sites=set.intersection(*(union(p) for p,n in rowsf))
 print(f,len(rowsf),len({(frozenset(union(p)),n) for p,n in rowsf}),len(sites),sum((m[i]&7475).bit_count() for i in sites),sorted(sites))
 for n in (13,14,15):
  ps=[union(p) for p,j in rowsf if j==n]
  if ps:print(" ",n,len(ps),len(set.intersection(*ps)))
PY
## Stop and success conditions
Require integer replay over all scopes before publishing exclusions.
