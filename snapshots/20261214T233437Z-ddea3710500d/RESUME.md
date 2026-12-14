# Resume T-840
## Goal
Improve 37–39 after #2901.
## Lead / hypothesis
Test all residual high supports on the fixed mixed selections.
## Spec
suite/research/multiset_residual_completion_20261214/protocol.txt on research/multiset-residual-completion-20261214, draft #2913.
## State
Parent cache at ~/work/.T797/fresh/parent from #2889. Results in /home/adamburan/work/.T840.
## Next steps
From suite/research/multiset_residual_completion_20261214 follow protocol.txt. Run command below then inspect outputs.
## Runs in flight
Host wrx90, shell 736045, /home/adamburan/work/.T840. set -e;exp build -- g++ -std=c++17 -O3 residual.cpp -o "$w/residual";exp compute -- python3 -Bu test_residual.py "$w/residual" >"$w/test.log" 2>&1
## Stop and success conditions
Require integer replay over all scopes before publishing exclusions.
