# Resume T-834
## Goal
Improve 37–39 after #2901.
## Lead / hypothesis
Check limits on seven-large low counts.
## Spec
suite/research/multiset_seven_limit_20261214/protocol.txt on research/multiset-seven-limit-20261214, draft #2909.
## State
Parent cache at ~/work/.T797/fresh/parent from #2889. Results in /home/adamburan/work/.T834.
## Next steps
From suite/research/multiset_seven_limit_20261214 follow protocol.txt. Run command below then inspect outputs.
## Runs in flight
Host wrx90, shell 456441, /home/adamburan/work/.T834. cd "$w/../.T824";exp compute -- python3 -B widepair.py && { bash runpair 8 & bash runpair 19 & wait; }
## Stop and success conditions
Require integer replay over all scopes before publishing exclusions.
