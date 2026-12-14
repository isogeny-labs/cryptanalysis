# Resume T-824
## Goal
Improve 37–39 after #2901.
## Lead / hypothesis
Classify the omitted triples and check quota certificates.
## Spec
suite/research/multiset_omissions_20261214/protocol.txt on research/multiset-omissions-20261214, draft #2905.
## State
Parent cache at ~/work/.T797/fresh/parent from #2889. Results in /home/adamburan/work/.T824.
## Next steps
From suite/research/multiset_omissions_20261214 follow protocol.txt. Run command below then inspect outputs.
## Runs in flight
Host wrx90, shell 3798091, /home/adamburan/work/.T824. exp compute -- python3 -B test_omissions.py "$w/../.T821/fresh/data/data/data/data" >"$w/first.log" 2>&1 & cd ../../../tools/lean;exp build -- python3 -B -m unittest test_registered_mathlib_sources test_replay_induced_transfer >"$w/tests.log" 2>&1;wait
## Stop and success conditions
Require integer replay over all scopes before publishing exclusions.
