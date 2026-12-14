# Resume T-837
## Goal
Improve 37–39 after #2901.
## Lead / hypothesis
Test the remaining two packs by branching on full selections.
## Spec
suite/research/multiset_low_misses_20261214/protocol.txt on research/multiset-low-misses-20261214, draft #2910.
## State
Parent cache at ~/work/.T797/fresh/parent from #2889. Results in /home/adamburan/work/.T837.
## Next steps
From suite/research/multiset_low_misses_20261214 follow protocol.txt. Run command below then inspect outputs.
## Runs in flight
Host wrx90, shell 583467, /home/adamburan/work/.T837. cd "$w";exp compute -- python3 -B checksingle.py >singleproof.log 2>&1 & cd ../.T824;bash run16 8 & bash run16 19 & wait
## Stop and success conditions
Require integer replay over all scopes before publishing exclusions.
