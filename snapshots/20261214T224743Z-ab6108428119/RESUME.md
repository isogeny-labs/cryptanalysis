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
Host wrx90, shell 400650, /home/adamburan/work/.T834. set -e;root="$w/../.T824/fresh/data/data/data/data/data";exp compute -- python3 -B "$w/export.py" "$root";exp compute -- python3 -B controls.py "$root";bash check.sh "$root" >"$w/final.log" 2>&1
## Stop and success conditions
Require integer replay over all scopes before publishing exclusions.
