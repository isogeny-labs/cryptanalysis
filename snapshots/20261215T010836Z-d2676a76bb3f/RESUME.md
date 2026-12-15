# Resume T-851
## Goal
Improve 37–39 after #2901.
## Lead / hypothesis
Test n=14 with four common supports and both full count endpoints.
## Spec
suite/research/multiset_four_min_20261214/protocol.txt on research/multiset-four-min-20261214, draft #2919.
## State
Parent cache at ~/work/.T797/fresh/parent from #2889. Results in /home/adamburan/work/.T851.
## Next steps
From suite/research/multiset_four_min_20261214 follow protocol.txt. Run command below then inspect outputs.
## Runs in flight
Host wrx90, shell 1334865, /home/adamburan/work/.T851. cd "$w";exp compute -- python3 -Bu more.py twins "cert[67]*:13:5.json" >twins.log 2>&1 & pid=$!;exp compute -- python3 -Bu more.py twins14 "cert[67]*:14:6.json" >twins14.log 2>&1;wait "$pid"
## Stop and success conditions
Require integer replay over all scopes before publishing exclusions.
