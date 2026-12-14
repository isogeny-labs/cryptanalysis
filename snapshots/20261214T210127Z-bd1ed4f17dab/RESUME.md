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
Host wrx90, shell 3562224, /home/adamburan/work/.T818. cd ~/work/.T816;exp build -- g++ -O3 -std=c++17 -shared -fPIC "$w/exact.cpp" -o "$w/exact.so";jobs=();for ki in 4-29 4-32 5-20 5-21;do exp compute -- ../.T792/env/bin/python "$w/exact.py" ../.T797 "${ki%-*}" "${ki#*-}" >"$w/exact$ki" 2>&1 & jobs+=("$!");done;for p in "${jobs[@]}";do wait "$p";done
## Stop and success conditions
Require integer replay over all scopes before publishing exclusions.
