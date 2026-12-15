# Resume T-851
## Goal
Improve 37–39 after #2901.
## Lead / hypothesis
Test n=14 with four common supports and both full count endpoints.
## Spec
suite/research/multiset_four_min_20261214/protocol.txt on research/multiset-four-min-20261214, draft #2919.
## State
Parent cache at ~/work/.T797/fresh/parent from #2889. Results in /home/adamburan/work/.T851.
## Next steps
From suite/research/multiset_four_min_20261214 follow protocol.txt. Run command below then inspect outputs.
## Runs in flight
Host wrx90, shell 1309551, /home/adamburan/work/.T851. set -e; (cd "$w";exp compute -- python3 -Bu export.py packed "cert*.json" >packed.log 2>&1);cp "$w"/packed/{charges.txt,trees.json} .;set -e;root="$w/../.T831/fresh/data/data/data/data/data/data/data/data";bash check.sh "$root" >"$w/final.log" 2>&1;tail -1 "$w/final.log"
## Stop and success conditions
Require integer replay over all scopes before publishing exclusions.
