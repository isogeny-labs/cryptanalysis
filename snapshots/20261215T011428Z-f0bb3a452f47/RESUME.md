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
Host wrx90, shell 1388774, /home/adamburan/work/.T852. set -e;cd ../multiset_four_min_20261214;exp compute -- python3 -B "$w/counts.py" >"$w/counts.log";cd "$w";exp compute -- python3 -Bu export.py packed "cert[689]*.json" >packed.log 2>&1;cat packed.log counts.log
## Stop and success conditions
Require integer replay over all scopes before publishing exclusions.
