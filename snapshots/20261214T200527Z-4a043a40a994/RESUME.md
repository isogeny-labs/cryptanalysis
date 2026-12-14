# Resume T-812
## Goal
Improve 37–39 after #2896.
## Lead / hypothesis
Test signed row prices after individual exclusions.
## Spec
suite/research/multiset_forced_20261214/protocol.txt on research/multiset-forced-20261214, draft #2896.
## State
Parent cache at ~/work/.T797/fresh/parent from #2889. Results in /home/adamburan/work/.T812.
## Next steps
From suite/research/multiset_forced_20261214 follow protocol.txt. Run command below then inspect outputs.
## Runs in flight
Host wrx90, shell 3205165, /home/adamburan/work/.T812. exp compute -- python3 -B "$w/ledger.py" && exp compute -- python3 -B test_forced.py "$w/fresh/data" >"$w/table.log"
## Stop and success conditions
Require integer replay over all scopes before publishing exclusions.
