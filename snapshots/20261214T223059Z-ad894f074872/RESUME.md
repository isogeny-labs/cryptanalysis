# Resume T-831
## Goal
Improve 37–39 after #2901.
## Lead / hypothesis
Check site 199 and continue the packing searches.
## Spec
suite/research/multiset_site_199_20261214/protocol.txt on research/multiset-site-199-20261214, draft #2908.
## State
Parent cache at ~/work/.T797/fresh/parent from #2889. Results in /home/adamburan/work/.T831.
## Next steps
From suite/research/multiset_site_199_20261214 follow protocol.txt. Run command below then inspect outputs.
## Runs in flight
Host wrx90, shell 263963, /home/adamburan/work/.T831. set -e;root="$w/../.T824/fresh/data/data/data/data/data";exp build -- "$HOME"/.elan/bin/lean Site199.lean >lean-axioms.txt;exp compute -- python3 -B controls.py "$root";bash ../multiset_full_counts_20261214/check.sh "$root" >"$w/parent.log" 2>&1;diff "$w/parent.log" "$w/../.T829/final.log";bash check.sh "$root" >"$w/final.log" 2>&1
## Stop and success conditions
Require integer replay over all scopes before publishing exclusions.
