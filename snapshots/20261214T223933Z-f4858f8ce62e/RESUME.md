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
Host wrx90, shell 341773, /home/adamburan/work/.T831. set -e;bash replay.sh "$w/fresh" >"$w/fresh.log" 2>&1;tail -n "$(wc -l <"$w/final.log")" "$w/fresh.log" | diff "$w/final.log" -;echo MATCH
## Stop and success conditions
Require integer replay over all scopes before publishing exclusions.
