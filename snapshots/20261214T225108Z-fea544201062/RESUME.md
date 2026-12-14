# Resume T-834
## Goal
Improve 37–39 after #2901.
## Lead / hypothesis
Check limits on seven-large low counts.
## Spec
suite/research/multiset_seven_limit_20261214/protocol.txt on research/multiset-seven-limit-20261214, draft #2909.
## State
Parent cache at ~/work/.T797/fresh/parent from #2889. Results in /home/adamburan/work/.T834.
## Next steps
From suite/research/multiset_seven_limit_20261214 follow protocol.txt. Run command below then inspect outputs.
## Runs in flight
Host wrx90, shell 422454, /home/adamburan/work/.T834. set -e;cd "$w";exp compute -- python3 -B generate.py;exp build -- g++ -O3 -shared -fPIC last.cpp -o last.so;cd ../.T816;for p in 8,9,15,17 9,15,17,19;do exp compute -- ../.T792/env/bin/python -B ../.T834/last.py ../.T797 4 "$p" 1 2 16 32 256 1024 2048 4096 >"$w/last$p.log" 2>&1 & done;wait
## Stop and success conditions
Require integer replay over all scopes before publishing exclusions.
