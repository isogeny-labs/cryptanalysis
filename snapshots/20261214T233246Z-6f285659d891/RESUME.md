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
Host wrx90, shell 712264, /home/adamburan/work/.T840. set -e;cd "$w";exp build -- g++ -O3 -I../.T808 scope.cpp -o scope;for i in 441 500;do exp compute -- ./scope ../.T824/freefix1-0-0-round12-1-0-$i-19 <../.T816/p/ten >all$i 2>scope$i.log;done
## Stop and success conditions
Require integer replay over all scopes before publishing exclusions.
