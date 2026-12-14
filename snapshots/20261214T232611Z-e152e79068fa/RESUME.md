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
Host wrx90, shell 686202, /home/adamburan/work/.T838. set -e;cd "$w/../.T824";for q in 441 500;do f=round12-1-0-$q-19;awk "NF && \$1<0.99999{exit 1}" "$f";cut -d" " -f2- "$f" >"mixed1-0-0-$f";exp compute -- ../.T792/env/bin/python -B facefill.py 1 0 0 "$f" >"fill-$f.log" 2>&1 & done;wait
## Stop and success conditions
Require integer replay over all scopes before publishing exclusions.
