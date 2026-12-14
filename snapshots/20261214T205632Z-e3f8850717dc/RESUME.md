# Resume T-818
## Goal
Improve 37–39 after #2901.
## Lead / hypothesis
Test paired small extensions of six large selections and signed prices.
## Spec
suite/research/multiset_six_20261214/protocol.txt on research/multiset-six-20261214, draft #2901.
## State
Parent cache at ~/work/.T797/fresh/parent from #2889. Results in /home/adamburan/work/.T818.
## Next steps
From suite/research/multiset_six_20261214 follow protocol.txt. Run command below then inspect outputs.
## Runs in flight
Host wrx90, shell 3537974, /home/adamburan/work/.T818. cd ../../..;exp compute -- python3 -B "$HOME/work/.T816/seals.py";exp compute -- python3 -B -m unittest tools.lean.test_replay_induced_transfer tools.lean.test_formal_projects tools.lean.test_registered_mathlib_sources
## Stop and success conditions
Require integer replay over all scopes before publishing exclusions.
