# Resume T-852
## Goal
Improve 37–39 after #2901.
## Lead / hypothesis
Test full selections for both four-support families and the exchange at five.
## Spec
suite/research/multiset_full_interval_20261214/protocol.txt on research/multiset-full-interval-20261214, draft #2920.
## State
Parent cache at ~/work/.T797/fresh/parent from #2889. Results in /home/adamburan/work/.T852.
## Next steps
From suite/research/multiset_full_interval_20261214 follow protocol.txt. Run command below then inspect outputs.
## Runs in flight
Host wrx90, shell 1387749, /home/adamburan/work/.T852. set -e;cd "$w";python3 -B makespare.py;exp build -- g++ -O3 -fPIC -shared spare.cpp -o spare.so;cd ../.T816;for mode in H E;do exp compute -- ../.T792/env/bin/python -Bu "$w/spare.py" "$mode" ../.T797 4 9,15,17,19:15:5 1 2 16 32 256 1024 2048 4096 >"$w/$mode.log" 2>&1;done
## Stop and success conditions
Require integer replay over all scopes before publishing exclusions.
