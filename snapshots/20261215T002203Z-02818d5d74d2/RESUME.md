# Resume T-844
## Goal
Improve 37–39 after #2901.
## Lead / hypothesis
Check the five-fiber half-integral obstruction.
## Spec
suite/research/multiset_half_count_20261214/protocol.txt on research/multiset-half-count-20261214, draft #2915.
## State
Parent cache at ~/work/.T797/fresh/parent from #2889. Results in /home/adamburan/work/.T844.
## Next steps
From suite/research/multiset_half_count_20261214 follow protocol.txt. Run command below then inspect outputs.
## Runs in flight
Host wrx90, shell 989507, /home/adamburan/work/.T844. set -e;exp build -- lean HalfCount.lean >"$w/axioms";diff -u lean-axioms.txt "$w/axioms";cd ../../..;sha256sum -c suite/research/multiset_half_count_20261214/parent.sha256; (exp compute -- python3 -B ../.T816/seals.py;cd tools/lean;exp build -- python3 -B -m unittest test_registered_mathlib_sources test_replay_induced_transfer) >"$w/tests.log" 2>&1;tail -6 "$w/tests.log"
## Stop and success conditions
Require integer replay over all scopes before publishing exclusions.
