# Resume T-829
## Goal
Improve 37–39 after #2901.
## Lead / hypothesis
Check signed full counts and joint budgets.
## Spec
suite/research/multiset_full_counts_20261214/protocol.txt on research/multiset-full-counts-20261214, draft #2907.
## State
Parent cache at ~/work/.T797/fresh/parent from #2889. Results in /home/adamburan/work/.T829.
## Next steps
From suite/research/multiset_full_counts_20261214 follow protocol.txt. Run command below then inspect outputs.
## Runs in flight
Host wrx90, shell 3058, /home/adamburan/work/.T829. set -e;root="$w/../.T824/fresh/data/data/data/data/data";(cd ../../..;exp compute -- python3 -B ../.T816/seals.py;cd tools/lean;exp build -- python3 -B -m unittest test_registered_mathlib_sources test_replay_induced_transfer) >"$w/tests.log" 2>&1;bash ../multiset_omissions_20261214/check.sh "$root" >"$w/parent.log" 2>&1;diff "$w/parent.log" "$w/../.T824/verified.log";bash check.sh "$root" >"$w/final.log" 2>&1
## Stop and success conditions
Require integer replay over all scopes before publishing exclusions.
