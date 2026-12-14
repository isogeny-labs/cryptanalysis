# Resume T-829
## Goal
Improve 37–39 after #2901.
## Lead / hypothesis
Check signed full counts and joint budgets.
## Spec
suite/research/multiset_full_counts_20261214/protocol.txt on research/multiset-full-counts-20261214, draft #2907.
## State
Parent cache at ~/work/.T797/fresh/parent from #2889. Results in /home/adamburan/work/.T829.
## Next steps
From suite/research/multiset_full_counts_20261214 follow protocol.txt. Run command below then inspect outputs.
## Runs in flight
Host wrx90, shell 4159342, /home/adamburan/work/.T829. cd "$w/../.T816";exp compute -- ../.T792/env/bin/python -B "$w/four.py" ../.T797 4 0 1 2 16 32 256 1024 2048 4096 >"$w/four.log" 2>&1
## Stop and success conditions
Require integer replay over all scopes before publishing exclusions.
