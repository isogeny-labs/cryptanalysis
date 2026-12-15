# Resume T-845
## Goal
Improve 37–39 after #2901.
## Lead / hypothesis
Test both counts at joint endpoints.
## Spec
suite/research/multiset_joint_endpoints_20261214/protocol.txt on research/multiset-joint-endpoints-20261214, draft #2916.
## State
Parent cache at ~/work/.T797/fresh/parent from #2889. Results in /home/adamburan/work/.T845.
## Next steps
From suite/research/multiset_joint_endpoints_20261214 follow protocol.txt. Run command below then inspect outputs.
## Runs in flight
Host wrx90, shell 1059929, /home/adamburan/work/.T845. set -e;(cd "$w";cp final.log prior.log;python3 -B list.py;exp compute -- python3 -Bu selected.py ten "cert*.json";python3 -B freeze.py ten);set -e;root="$w/../.T831/fresh/data/data/data/data/data/data/data/data";bash check.sh "$root" >"$w/final.log" 2>&1;tail -1 "$w/final.log"
## Stop and success conditions
Require integer replay over all scopes before publishing exclusions.
