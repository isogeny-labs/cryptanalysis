# Resume T-842
## Goal
Improve 37–39 after #2901.
## Lead / hypothesis
Verify minimum seven-large counts with support 14.
## Spec
suite/research/multiset_support14_20261214/protocol.txt on research/multiset-support14-20261214, draft #2914.
## State
Parent cache at ~/work/.T797/fresh/parent from #2889. Results in /home/adamburan/work/.T842.
## Next steps
From suite/research/multiset_support14_20261214 follow protocol.txt. Run command below then inspect outputs.
## Runs in flight
Host wrx90, shell 782286, /home/adamburan/work/.T842. set -e;cd ../../..;sha256sum -c suite/research/multiset_support14_20261214/parent.sha256; (exp compute -- python3 -B ../.T816/seals.py;cd tools/lean;exp build -- python3 -B -m unittest test_registered_mathlib_sources test_replay_induced_transfer) >"$w/tests.log" 2>&1;tail -6 "$w/tests.log"
## Stop and success conditions
Require integer replay over all scopes before publishing exclusions.
