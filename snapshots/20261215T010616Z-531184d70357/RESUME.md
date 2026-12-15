# Resume T-851
## Goal
Improve 37–39 after #2901.
## Lead / hypothesis
Test n=14 with four common supports and both full count endpoints.
## Spec
suite/research/multiset_four_min_20261214/protocol.txt on research/multiset-four-min-20261214, draft #2919.
## State
Parent cache at ~/work/.T797/fresh/parent from #2889. Results in /home/adamburan/work/.T851.
## Next steps
From suite/research/multiset_four_min_20261214 follow protocol.txt. Run command below then inspect outputs.
## Runs in flight
Host wrx90, shell 1313842, /home/adamburan/work/.T851. set -e;exp build -- lean FourMin.lean >"$w/axioms";diff -u lean-axioms.txt "$w/axioms";cd ../../..;sha256sum -c suite/research/multiset_four_min_20261214/parent.sha256; (exp compute -- python3 -B ../.T816/seals.py;cd tools/lean;exp build -- python3 -B -m unittest test_registered_mathlib_sources test_replay_induced_transfer) >"$w/tests.log" 2>&1;tail -6 "$w/tests.log"
## Stop and success conditions
Require integer replay over all scopes before publishing exclusions.
