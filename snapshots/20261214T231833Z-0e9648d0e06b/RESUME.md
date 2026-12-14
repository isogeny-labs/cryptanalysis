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
Host wrx90, shell 623547, /home/adamburan/work/.T838. set -e;cd "$w/../.T824";f=mode12-1-0-119-12;exp compute -- ../.T792/env/bin/python -B anchor_sat.py 1 1 0 12 "$f" 19,17 >"solve-$f-51.log" 2>&1;if test -s "mixed1-0-51-$f";then exp compute -- ../.T792/env/bin/python -B facefill.py 1 0 51 "$f" >"fill-$f-51.log" 2>&1;fi
## Stop and success conditions
Require integer replay over all scopes before publishing exclusions.
