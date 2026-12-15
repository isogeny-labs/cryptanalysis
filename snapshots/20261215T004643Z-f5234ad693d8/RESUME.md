# Resume T-847
## Goal
Improve 37–39 after #2901.
## Lead / hypothesis
Transfer the support 14 exclusion by equal site unions.
## Spec
suite/research/multiset_site93_20261214/protocol.txt on research/multiset-site93-20261214, draft #2917.
## State
Parent cache at ~/work/.T797/fresh/parent from #2889. Results in /home/adamburan/work/.T847.
## Next steps
From suite/research/multiset_site93_20261214 follow protocol.txt. Run command below then inspect outputs.
## Runs in flight
Host wrx90, shell 1142987, /home/adamburan/work/.T847. cd "$w";exp compute -- python3 -Bu newcheck.py newproof "cert*.json" >newcheck.log 2>&1 & pid=$!; bash mini.sh;wait "$pid"
## Stop and success conditions
Require integer replay over all scopes before publishing exclusions.
