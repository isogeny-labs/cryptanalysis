# Resume T-818
## Goal
Improve 37–39 after #2901.
## Lead / hypothesis
Test paired small extensions of six large selections and signed prices.
## Spec
suite/research/multiset_six_20261214/protocol.txt on research/multiset-six-20261214, draft #2901.
## State
Parent cache at ~/work/.T797/fresh/parent from #2889. Results in /home/adamburan/work/.T818.
## Next steps
From suite/research/multiset_six_20261214 follow protocol.txt. Run command below then inspect outputs.
## Runs in flight
Host wrx90, shell 3604549, /home/adamburan/work/.T818. exp build -- g++ -O3 -I../multiset_packing_20261214 "$w/allrest.cpp" -o "$w/allrest";cd "$w";exp compute -- timeout 60 ./allrest fixed <../.T816/p/ten >allr2 2>allr2.log && exp compute -- ../.T792/env/bin/python finish.py allr2 >finish2.log
## Stop and success conditions
Require integer replay over all scopes before publishing exclusions.
