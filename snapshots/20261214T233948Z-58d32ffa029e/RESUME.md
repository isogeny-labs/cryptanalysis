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
Host wrx90, shell 760577, /home/adamburan/work/.T840. set -e;cd "$w";exp build -- g++ -O3 filter.cpp -o filter;cat ../.T816/p/pair[0-3] | exp compute -- ./filter >pair.more;cat ../.T816/p/base[0-7] | exp compute -- ./filter >base.more;wc -l *.more;if test "$(cat *.more | wc -l)" -lt 300000;then exp compute -- ../.T792/env/bin/python -Bu broad.py 17 >broad.log 2>&1;fi
## Stop and success conditions
Require integer replay over all scopes before publishing exclusions.
