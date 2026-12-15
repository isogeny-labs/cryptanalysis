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
Host wrx90, shell 1281398, /home/adamburan/work/.T849. cd "$w";exp compute -- python3 -Bu next.py last12 "cert*:14:12.json" >last12.log 2>&1
## Stop and success conditions
Require integer replay over all scopes before publishing exclusions.
