# Resume T-849
## Goal
Improve 37–39 after #2901.
## Lead / hypothesis
Test n=12 and the full selection count with support 8.
## Spec
suite/research/multiset_twelve_20261214/protocol.txt on research/multiset-twelve-20261214, draft #2918.
## State
Parent cache at ~/work/.T797/fresh/parent from #2889. Results in /home/adamburan/work/.T849.
## Next steps
From suite/research/multiset_twelve_20261214 follow protocol.txt. Run command below then inspect outputs.
## Runs in flight
Host wrx90, shell 1211293, /home/adamburan/work/.T849. set -e;root="$w/../.T831/fresh/data/data/data/data/data/data/data/data";bash check.sh "$root" >"$w/final.log" 2>&1;tail -1 "$w/final.log";set -e;exp build -- lean Twelve.lean >"$w/axioms";diff -u lean-axioms.txt "$w/axioms";cd ../../..;sha256sum -c suite/research/multiset_twelve_20261214/parent.sha256; (exp compute -- python3 -B ../.T816/seals.py;cd tools/lean;exp build -- python3 -B -m unittest test_registered_mathlib_sources test_replay_induced_transfer) >"$w/tests.log" 2>&1;tail -6 "$w/tests.log"
## Stop and success conditions
Require integer replay over all scopes before publishing exclusions.
