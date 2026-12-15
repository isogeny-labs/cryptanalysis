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
Host wrx90, shell 1198501, /home/adamburan/work/.T849. set -e;cd "$w";python3 -B gen.py;exp build -- g++ -O3 -shared -fPIC fast.cpp -o fast.so;cd ../.T816;exp compute -- ../.T792/env/bin/python -Bu "$w/fast.py" ../.T797 5 0,8,9,15,17:12:10 1 2 16 32 256 1024 2048 4096 >"$w/fast.log" 2>&1
## Stop and success conditions
Require integer replay over all scopes before publishing exclusions.
