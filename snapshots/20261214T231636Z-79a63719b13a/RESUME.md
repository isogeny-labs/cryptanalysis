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
Host wrx90, shell 616884, /home/adamburan/work/.T838. set -e;exp build -- lean JointCounts.lean >lean-axioms.txt;cat lean-axioms.txt;root="$w/../.T831/fresh/data/data/data/data/data/data/data/data";exp compute -- python3 -B controls.py "$root" >"$w/controls.log" 2>&1;tail -1 "$w/controls.log"
## Stop and success conditions
Require integer replay over all scopes before publishing exclusions.
