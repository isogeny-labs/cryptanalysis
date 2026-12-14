# Resume T-816
## Goal
Improve 37–39 after #2897.
## Lead / hypothesis
Test signed row prices after individual exclusions.
## Spec
suite/research/multiset_joint_20261214/protocol.txt on research/multiset-joint-20261214, draft #2897.
## State
Parent cache at ~/work/.T797/fresh/parent from #2889. Results in /home/adamburan/work/.T816.
## Next steps
From suite/research/multiset_joint_20261214 follow protocol.txt. Run command below then inspect outputs.
## Runs in flight
Host wrx90, shell 3352223, /home/adamburan/work/.T816. lean Joint.lean >lean-axioms.txt || { cat lean-axioms.txt; exit 1; };cat lean-axioms.txt
## Stop and success conditions
Require integer replay over all scopes before publishing exclusions.
