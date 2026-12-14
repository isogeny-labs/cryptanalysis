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
Host wrx90, shell 615171, /home/adamburan/work/.T838. set -e;root="$w/../.T831/fresh/data/data/data/data/data/data/data/data";exp compute -- python3 -B "$w/extend.py";exp compute -- python3 -Bu test_joint.py "$root" >"$w/first.log" 2>&1
## Stop and success conditions
Require integer replay over all scopes before publishing exclusions.
