# Resume T-849
## Goal
Improve 37–39 after #2901.
## Lead / hypothesis
Test n=12 and the full selection count with support 8.
## Spec
suite/research/multiset_twelve_20261214/protocol.txt on research/multiset-twelve-20261214, draft #2918.
## State
Parent cache at ~/work/.T797/fresh/parent from #2889. Results in /home/adamburan/work/.T849.
## Next steps
From suite/research/multiset_twelve_20261214 follow protocol.txt. Run command below then inspect outputs.
## Runs in flight
Host wrx90, shell 1214865, /home/adamburan/work/.T849. cd "$w";exp compute -- python3 -Bu fresh.py one11 "cert*:13:11.json" >one11.log 2>&1 & pid=$!;cd ../.T816;exp compute -- ../.T792/env/bin/python -Bu "$w/other.py" ../.T797 5 0,9,15,17,19:12:9 1 2 16 32 256 1024 2048 4096 >"$w/other.log" 2>&1;wait "$pid"
## Stop and success conditions
Require integer replay over all scopes before publishing exclusions.
