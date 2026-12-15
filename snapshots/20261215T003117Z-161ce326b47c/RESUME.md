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
Host wrx90, shell 1040916, /home/adamburan/work/.T845. w="$w/../.T844";cd "$w/../.T816";exp compute -- ../.T792/env/bin/python -Bu "$w/bundle.py" ../.T797 5 0,8,9,15,17:14:7 1 2 16 32 256 1024 2048 4096 >"$w/other0.log" 2>&1
## Stop and success conditions
Require integer replay over all scopes before publishing exclusions.
