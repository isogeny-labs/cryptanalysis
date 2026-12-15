# Resume T-844
## Goal
Improve 37–39 after #2901.
## Lead / hypothesis
Check the five-fiber half-integral obstruction.
## Spec
suite/research/multiset_half_count_20261214/protocol.txt on research/multiset-half-count-20261214, draft #2915.
## State
Parent cache at ~/work/.T797/fresh/parent from #2889. Results in /home/adamburan/work/.T844.
## Next steps
From suite/research/multiset_half_count_20261214 follow protocol.txt. Run command below then inspect outputs.
## Runs in flight
Host wrx90, shell 1018921, /home/adamburan/work/.T844. exp build -- g++ -O3 -fPIC -shared "$w/bands.cpp" -o "$w/bands.so" && cd "$w/../.T816" && exp compute -- ../.T792/env/bin/python -Bu "$w/bands.py" ../.T797 5 0,8,9,15,17:14:7 1 2 16 32 256 1024 2048 4096 >"$w/bands.log" 2>&1
## Stop and success conditions
Require integer replay over all scopes before publishing exclusions.
