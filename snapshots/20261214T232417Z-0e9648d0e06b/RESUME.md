# Resume T-838
## Goal
Improve 37–39 after #2901.
## Lead / hypothesis
Combine integer bounds on full and seven-large selection counts.
## Spec
suite/research/multiset_joint_counts_20261214/protocol.txt on research/multiset-joint-counts-20261214, draft #2911.
## State
Parent cache at ~/work/.T797/fresh/parent from #2889. Results in /home/adamburan/work/.T838.
## Next steps
From suite/research/multiset_joint_counts_20261214 follow protocol.txt. Run command below then inspect outputs.
## Runs in flight
Host wrx90, shell 675680, /home/adamburan/work/.T838. cd "$w/../.T824";for i in 441 500;do exp compute -- ../.T792/env/bin/python -B round.py "$i" 1 0 12 19,17 >"round-$i.log" 2>&1 & done;wait
## Stop and success conditions
Require integer replay over all scopes before publishing exclusions.
