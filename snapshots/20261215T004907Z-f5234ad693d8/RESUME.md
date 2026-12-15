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
Host wrx90, shell 1181482, /home/adamburan/work/.T847. set -e;cd "$w";python3 -B maketri.py;grep tri.so tri.py;exp compute -- python3 -Bu newcheck.py check12 "cert*:12:9.json" >check12.log 2>&1 & pid=$!;cd ../.T816;exp compute -- ../.T792/env/bin/python -Bu "$w/tri.py" ../.T797 5 1,8,9,15,17:12:9 1 2 16 32 256 1024 2048 4096 >"$w/tri2.log" 2>&1;wait "$pid"
## Stop and success conditions
Require integer replay over all scopes before publishing exclusions.
