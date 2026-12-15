# Resume T-854
## Goal
Improve 37–39 after #2920.
## Lead / hypothesis
Check both allocations of the last miss and test subsequent endpoints.
## Spec
suite/research/multiset_one_miss_20261214/protocol.txt on research/multiset-one-miss-20261214, draft #2923.
## State
Parent cache at ~/work/.T797/fresh/parent from #2889. Results in /home/adamburan/work/.T854.
## Next steps
From suite/research/multiset_one_miss_20261214 follow protocol.txt. Run command below then inspect outputs.
## Runs in flight
Host wrx90, shell 1616201, /home/adamburan/work/.T854. set -e;cd ../../..;sha256sum -c suite/research/multiset_one_miss_20261214/parent.sha256; (exp compute -- python3 -B ../.T816/seals.py;cd tools/lean;exp build -- python3 -B -m unittest test_registered_mathlib_sources test_replay_induced_transfer) >"$w/tests.log" 2>&1;tail -6 "$w/tests.log"
## Stop and success conditions
Require integer replay over all scopes before publishing exclusions.
