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
Host wrx90, shell 1636651, /home/adamburan/work/.T854. cd "$w";exp compute -- python3 -B makefivecheck.py;cd ../.T852;exp compute -- python3 -Bu casecheck.py E896 "cert8,9,14*:15:6.json" E >E896.log 2>&1;exp compute -- python3 -Bu casecheck.py Hk5 "cert6*:13:*.json" H >Hk5.log 2>&1
## Stop and success conditions
Require integer replay over all scopes before publishing exclusions.
