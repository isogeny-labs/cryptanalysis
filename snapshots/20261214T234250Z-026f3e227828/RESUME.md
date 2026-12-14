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
Host wrx90, shell 779767, /home/adamburan/work/.T842. set -e;exp build -- lean Support14.lean >lean-axioms.txt;cat lean-axioms.txt
## Stop and success conditions
Require integer replay over all scopes before publishing exclusions.
