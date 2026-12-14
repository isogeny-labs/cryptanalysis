# Resume T-801
## Goal
Improve 37–40 after #2889.
## Lead / hypothesis
Pin the restrictive high covers jointly with eighteen low rows, then fill residual memberships.
## Spec
suite/research/multiset_completion_20261214/protocol.txt on research/multiset-completion-20261214, draft #2891.
## State
Parent cache at ~/work/.T797/fresh/parent from #2889. Results in /home/adamburan/work/.T801.
## Next steps
From suite/research/multiset_completion_20261214 follow protocol.txt. Run command below then inspect outputs.
## Runs in flight
Host wrx90, shell 2785679, /home/adamburan/work/.T801. set -e;exp build -- g++ -std=c++17 -O3 -Wall -Wextra residual.cpp -o "$w/residualfin";exp compute -- "$w/residualfin" assignments.txt <"$w/p/ten" >"$w/reproduce";cmp "$w/reproduce" "$w/resfixedj33";exp compute -- /home/adamburan/work/.T792/env/bin/python -B finish.py assignments.txt "$w/p/ten" "$w/reproduce" "$w/repaired"
## Stop and success conditions
Require all 57 rows to pass dual checks, 18 at cap nine and 39 at cap ten, before export.
