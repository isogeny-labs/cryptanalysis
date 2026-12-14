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
Host wrx90, shell 741099, /home/adamburan/work/.T840. set -e;./replay.sh >"$w/replay.log" 2>&1;tail -2 "$w/replay.log"|diff - "$w/test.log";exp build -- lean ResidualCompletion.lean | diff - lean-axioms.txt;set -e;cd ../../..;sha256sum -c suite/research/multiset_residual_completion_20261214/parent.sha256; (exp compute -- python3 -B ../.T816/seals.py;cd tools/lean;exp build -- python3 -B -m unittest test_registered_mathlib_sources test_replay_induced_transfer) >"$w/tests.log" 2>&1;tail -6 "$w/tests.log"
## Stop and success conditions
Require integer replay over all scopes before publishing exclusions.
