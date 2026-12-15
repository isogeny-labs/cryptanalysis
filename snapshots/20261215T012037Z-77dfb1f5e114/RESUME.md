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
Host wrx90, shell 1422722, /home/adamburan/work/.T852. cd "$w";exp compute -- python3 -Bu casecheck.py H812 "cert8*:15:12.json" H >H812.log 2>&1 & pid=$!;exp compute -- python3 -Bu casecheck.py E912 "cert9*:15:12.json" E >E912.log 2>&1;wait "$pid"
## Stop and success conditions
Require integer replay over all scopes before publishing exclusions.
