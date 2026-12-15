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
Host wrx90, shell 1363806, /home/adamburan/work/.T851. cd "$w/../.T816";exp compute -- ../.T792/env/bin/python -Bu "$w/robust.py" ../.T797 4 9,15,17,19:14:9 1 2 16 32 256 1024 2048 4096 >"$w/robust.log" 2>&1
## Stop and success conditions
Require integer replay over all scopes before publishing exclusions.
